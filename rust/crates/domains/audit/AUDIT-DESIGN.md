Worked for 1m 17s

### VIMBAI — Universal Audit, Assurance, Compliance and Evidence Infrastructure

### AUDIT-DESIGN.md

| Property                | Specification                                          |
| ----------------------- | ------------------------------------------------------ |
| Repository              | Benwellonedge28/Vimbai                                 |
| Target directory        | rust/crates/domains/audit/                             |
| Existing Cargo package  | vimbai_service_audit                                   |
| Architecture layer      | Specialist domain                                      |
| Implementation language | Safe Rust                                              |
| Target design readiness | D4                                                     |
| Deployment              | Offline, self-hosted, cloud, distributed and federated |
| Design approach         | Expand and correct the existing implementation         |

### 1\. Actual repository inspection

I accessed the actual Vimbai repository through the Repository Manager and pinned the inspection to commit:

```text
1dab628c57291b0ded14b7dccd9f222caa9bb4c5
```

[View the actual Audit crate](https://github.com/Benwellonedge28/Vimbai/tree/1dab628c57291b0ded14b7dccd9f222caa9bb4c5/rust/crates/domains/audit?utm_source=chatgpt.com).

### 1.1 Important repository discovery

The existing `AUDIT-DESIGN.md` contains the Analytics design document rather than the Audit design document.

The file begins with:

```text
VIMBAI — Universal Analytics and Performance
Intelligence Infrastructure

ANALYTICS-DESIGN.md
```

It references `vimbai_service_analytics` and the Analytics directory.

[Inspect the incorrectly placed AUDIT-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/1dab628c57291b0ded14b7dccd9f222caa9bb4c5/rust/crates/domains/audit/AUDIT-DESIGN.md?utm_source=chatgpt.com).

This document is intended to replace that incorrectly placed design after review.

### 1.2 Existing directory structure

```text
rust/crates/domains/audit/
├── AUDIT-DESIGN.md
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── compliance.rs
    ├── engagement.rs
    └── sampling.rs
```

Audit is already an implemented Rust crate. It must not be recreated as a separate V2 crate.

### 1.3 Existing dependencies

The actual Cargo manifest declares:

```toml
[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

### 1.4 Existing crate entry point

The existing `lib.rs` exposes:

```rust
#![forbid(unsafe_code)]

pub mod compliance;
pub mod engagement;
pub mod sampling;
```

These three existing modules establish the initial architectural responsibilities.

| Existing module | Responsibility                                                                              |
| --------------- | ------------------------------------------------------------------------------------------- |
| engagement.rs   | Audit engagements, findings and reports                                                     |
| sampling.rs     | Attribute, value-based and stratified audit sampling                                        |
| compliance.rs   | Audit trails, resource versions, lineage, integrity verification and compliance assessments |

All three shall be expanded, corrected and reconciled with the wider Vimbai architecture.

### 2\. Purpose

Vimbai Audit shall become the authoritative domain for audit engagements, assurance activities, audit evidence management, independent verification, internal controls assessment, compliance assessment, forensic examination, audit sampling, findings, remediation monitoring and audit conclusions.

It shall enable authorised users and independent auditors to establish:

* Whether financial information is supported by sufficient appropriate evidence.

* Whether transactions are complete, accurate, authorised and traceable.

* Whether applicable accounting policies and organisational controls have been followed.

* Whether records have been altered, omitted or improperly disclosed.

* Whether identified deficiencies have been remediated.

* Whether an audit conclusion can be independently reproduced.

* Whether applicable regulatory and contractual obligations have been assessed.

Vimbai Audit shall support individuals, households, communities, sole traders, companies, financial institutions, insurance organisations, pension funds, governments, nonprofit organisations and international institutions.

Audit shall verify and assess authoritative information. It shall not become another Ledger Core, Accounting, Security, Risk, Statistics, Actuarial, Analytics or Reporting engine.

### 3\. Verified weaknesses in the existing implementation

The existing crate intentionally preserves several behaviours inherited from earlier Vimbai services. Some of these behaviours are explicitly documented as mathematically incorrect or incomplete.

They must not become permanent architectural requirements merely because existing tests reproduce them.

### 3.1 Audit sampling

[Actual sampling.rs](https://github.com/Benwellonedge28/Vimbai/blob/1dab628c57291b0ded14b7dccd9f222caa9bb4c5/rust/crates/domains/audit/src/sampling.rs?utm_source=chatgpt.com).

| Existing behaviour                                                    | Required correction                                                                  |
| --------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| Confidence factor is 1.96 for every confidence level of 95% or higher | Calculate the appropriate quantile for the selected confidence level and methodology |
| Confidence factor is 1.645 below 95%                                  | Support mathematically valid confidence levels                                       |
| Attribute sample sizing ignores expected deviation                    | Use an approved audit sampling methodology                                           |
| Monetary sampling uses an explicitly documented inverted formula      | Replace with validated monetary sampling methods                                     |
| Minimum sample size is hardcoded to 30                                | Derive sample size from audit objectives and methodology                             |
| Risk bands are fixed at 40 and 70                                     | Versioned, configurable risk classifications                                         |
| Stratified allocation is fixed at 50%, 35% and 15%                    | Methodology-dependent allocation                                                     |
| Stratified samples can exceed the nominal sample size                 | Validate allocation against the approved sampling design                             |
| Stratified selection takes records in their existing order            | Implement appropriate random or explicitly non-statistical selection                 |
| Default random seed is 42                                             | Generate and preserve an appropriate engagement-specific seed                        |
| Missing risk score defaults to 50                                     | Explicitly represent unavailable risk information                                    |
| Missing amount defaults to zero                                       | Distinguish missing monetary information from actual zero                            |
| 95% confidence is displayed as 9500%                                  | Correct percentage representation                                                    |
| Samples are calculated and discarded                                  | Preserve approved sampling plans, selections and evidence                            |

These weaknesses are particularly important because incorrect sampling can undermine an entire audit conclusion.

### 3.2 Audit engagements

[Actual engagement.rs](https://github.com/Benwellonedge28/Vimbai/blob/1dab628c57291b0ded14b7dccd9f222caa9bb4c5/rust/crates/domains/audit/src/engagement.rs?utm_source=chatgpt.com).

| Existing behaviour                                   | Required correction                                                 |
| ---------------------------------------------------- | ------------------------------------------------------------------- |
| Only tax, forensic, IT and operational audit types   | Extensible audit and assurance registry                             |
| Four engagement states                               | Governed engagement lifecycle                                       |
| Findings stored inside the engagement record         | Independently identifiable, versioned findings                      |
| Findings retrieved by scanning engagements           | Indexed, authorised finding retrieval                               |
| Engagement retrieval limited to 500 records          | Cursor-based pagination                                             |
| Default finding severity is medium                   | Explicit severity assessment                                        |
| Status changes validate the requested state name     | Validate permitted transitions and prerequisites                    |
| Remediation directly marks a finding remediated      | Require remediation evidence and independent verification           |
| Informational findings excluded from severity totals | Reconcile every reported finding category                           |
| Dates supplied by the caller                         | Separate authoritative recording time from asserted effective dates |

The existing engagement, finding and report functionality shall remain available during migration.

### 3.3 Audit trails and compliance

[Actual compliance.rs](https://github.com/Benwellonedge28/Vimbai/blob/1dab628c57291b0ded14b7dccd9f222caa9bb4c5/rust/crates/domains/audit/src/compliance.rs?utm_source=chatgpt.com).

The inspected implementation already provides:

* Audit event creation and retrieval.

* SHA-256 event checksums.

* Canonicalised event bodies.

* Resource version snapshots.

* Resource lineage.

* Individual event verification.

* Aggregate chain verification.

* Audit planning and report calculations.

* Book-scoped persistence.

These are useful foundations, but they do not yet establish independently verifiable, immutable audit infrastructure.

| Existing behaviour                                              | Required correction                                                |
| --------------------------------------------------------------- | ------------------------------------------------------------------ |
| Audit event retrieval limited to 500                            | Complete paginated verification                                    |
| Chain position derived from retrieved record count              | Atomic sequence allocation under the appropriate storage contract  |
| Event checksum covers selected fields                           | Versioned, comprehensive evidence envelope                         |
| Chain position is outside the documented checksum field list    | Authenticate sequence and predecessor relationships                |
| Verification folds event checksums into a calculated chain hash | Compare against independently trusted checkpoints                  |
| Resource version numbering ignores resource type                | Canonical resource identity including namespace and scope          |
| Version checksum covers state alone                             | Bind state to resource identity, revision and predecessor          |
| Lineage primarily follows correlation identifiers               | Typed, verifiable causal and provenance relationships              |
| Compliance calculations consume caller-supplied figures         | Require authoritative evidence or label unverified assertions      |
| Materiality calculations contain fixed percentage rules         | Approved, versioned audit methodologies and professional judgement |

A checksum alone does not prove that an event was authorised, that no events were deleted, or that the entire history was not replaced.

Audit integrity must therefore be designed end to end.

### 4\. Fundamental architectural requirements

| Characteristic            | Requirement                                                        |
| ------------------------- | ------------------------------------------------------------------ |
| Universal                 | Support all economic sectors, jurisdictions and Book types         |
| Independent               | Preserve auditor independence and segregation of duties            |
| Continuous                | Support ongoing audit without waiting for financial period closing |
| Immutable evidence        | Preserve original evidence and subsequent revisions                |
| Verifiable                | Enable independent verification of material conclusions            |
| Traceable                 | Connect findings to procedures, evidence and authoritative records |
| Deterministic             | Reproduce calculations under declared execution conditions         |
| Explainable               | Document the reasoning supporting conclusions                      |
| Extensible                | Introduce new audit methodologies without architectural rewrites   |
| Offline-first             | Support authorised audit work without compulsory connectivity      |
| Sovereign                 | Support independent self-hosted deployments                        |
| Secure                    | Integrate with Vimbai's zero-trust security architecture           |
| Confidential              | Protect working papers and sensitive audit evidence                |
| Resilient                 | Isolate audit failures from financial operations                   |
| Scalable                  | Support individuals through multinational and government audits    |
| Interoperable             | Support applicable international audit and evidence formats        |
| Resource-aware            | Adapt execution to available hardware                              |
| Historically reproducible | Reconstruct an audit using the information available at the time   |
| Safe                      | Enforce Safe Rust throughout the crate                             |

No arbitrary hardcoded limits shall govern the number of engagements, auditors, findings, procedures, evidence records, sampling populations, jurisdictions or reporting periods.

Explicit security protections and configurable resource budgets shall remain mandatory.

### 5\. Audit and assurance coverage

The crate shall support an extensible registry of audit and assurance activities.

| Audit family                 | Coverage                                                   |
| ---------------------------- | ---------------------------------------------------------- |
| Financial statement audit    | Financial information and applicable assertions            |
| Internal audit               | Governance, controls and organisational processes          |
| External audit               | Independent assurance engagements                          |
| Statutory audit              | Jurisdiction-specific statutory requirements               |
| Tax audit                    | Tax records, obligations and supporting evidence           |
| Forensic audit               | Investigation of suspected irregularities                  |
| Operational audit            | Efficiency and effectiveness                               |
| Compliance audit             | Regulatory, contractual and policy obligations             |
| Information technology audit | Technology controls and supporting evidence                |
| Cybersecurity audit          | Assessment of security controls                            |
| Performance audit            | Economy, efficiency and effectiveness                      |
| Government audit             | Public funds, programmes and accountability                |
| Procurement audit            | Purchasing, tendering and supplier processes               |
| Payroll audit                | Compensation, deductions and employee benefits             |
| Inventory audit              | Existence, completeness and inventory controls             |
| Asset audit                  | Existence, rights, condition and valuation evidence        |
| Investment audit             | Investment holdings, transactions and performance evidence |
| Treasury audit               | Cash, funding and financial risk controls                  |
| Insurance audit              | Policies, claims, reserves and underwriting controls       |
| Pension audit                | Contributions, benefits, assets and actuarial evidence     |
| Environmental audit          | Environmental obligations and performance evidence         |
| Sustainability assurance     | Applicable sustainability disclosures                      |
| Grant audit                  | Restricted funding and programme expenditure               |
| Project audit                | Project governance, expenditure and delivery               |
| Quality audit                | Quality management controls                                |
| Contract audit               | Contractual compliance and obligations                     |
| Fraud examination            | Evidence-based investigation                               |
| Continuous audit             | Ongoing evaluation of authorised records                   |
| Special-purpose audit        | Defined subject matter and criteria                        |
| Custom audit                 | Organisation-specific approved methodologies               |

Audit families shall be data-driven and versioned. The list above is not a permanent restriction.

### 6\. Comprehensive proposed directory structure

All additions below represent the target architecture, not claims that these files already exist.

### 6.1 Crate root

```text
rust/crates/domains/audit/
├── Cargo.toml
├── README.md
├── AUDIT-DESIGN.md
├── CHANGELOG.md
├── SECURITY.md
├── MIGRATION.md
├── COMPATIBILITY.md
├── CONFORMANCE.md
├── src/
├── schemas/
├── contracts/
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
├── types.rs
├── configuration.rs
├── capabilities.rs
├── version.rs
│
├── foundation/
├── context/
├── registry/
├── governance/
├── independence/
├── ethics/
├── engagement/
├── planning/
├── scope/
├── objectives/
├── criteria/
├── assertions/
├── materiality/
├── audit_risk/
├── controls/
├── procedures/
├── sampling/
├── populations/
├── testing/
├── substantive/
├── analytical_procedures/
├── evidence/
├── confirmations/
├── working_papers/
├── documentation/
├── trail/
├── resource_versions/
├── lineage/
├── integrity/
├── verification/
├── compliance/
├── regulatory/
├── financial_audit/
├── internal_audit/
├── external_audit/
├── forensic/
├── fraud_examination/
├── operational_audit/
├── performance_audit/
├── technology_audit/
├── security_audit/
├── public_sector/
├── procurement_audit/
├── taxation_audit/
├── payroll_audit/
├── inventory_audit/
├── asset_audit/
├── liability_audit/
├── investment_audit/
├── treasury_audit/
├── insurance_audit/
├── pension_audit/
├── actuarial_assurance/
├── environmental_audit/
├── sustainability_assurance/
├── grant_audit/
├── project_audit/
├── contract_audit/
├── group_audit/
├── related_parties/
├── going_concern/
├── subsequent_events/
├── estimates/
├── misstatements/
├── findings/
├── recommendations/
├── remediation/
├── follow_up/
├── conclusions/
├── opinions/
├── reporting/
├── review/
├── quality_management/
├── continuous_audit/
├── monitoring/
├── alerts/
├── investigations/
├── case_management/
├── chain_of_custody/
├── retention/
├── legal_hold/
├── disclosure/
├── provenance/
├── explainability/
├── accounting_integration/
├── ledger_integration/
├── analytics_integration/
├── statistics_integration/
├── actuarial_integration/
├── valuation_integration/
├── risk_integration/
├── standards_integration/
├── intelligence_integration/
├── reporting_integration/
├── economic_events/
├── security_integration/
├── privacy/
├── persistence/
├── execution/
├── concurrency/
├── offline/
├── synchronisation/
├── federation/
├── recovery/
├── interoperability/
├── migration/
├── compatibility/
├── validation/
└── diagnostics/
```

### 7\. Foundation infrastructure

```text
src/foundation/
├── mod.rs
├── identifiers.rs
├── references.rs
├── audit_context.rs
├── audit_status.rs
├── evidence_status.rs
├── assurance_level.rs
├── confidence_reference.rs
├── effective_dates.rs
├── revision.rs
├── versioning.rs
├── invariants.rs
├── result.rs
└── extensions.rs
```

Audit-specific identities shall reference Vimbai's canonical identifier infrastructure.

Required identities include:

```rust
pub struct EngagementId(/* canonical identifier */);
pub struct AuditPlanId(/* canonical identifier */);
pub struct ProcedureId(/* canonical identifier */);
pub struct EvidenceId(/* canonical identifier */);
pub struct FindingId(/* canonical identifier */);
pub struct WorkingPaperId(/* canonical identifier */);
pub struct SampleId(/* canonical identifier */);
pub struct ControlAssessmentId(/* canonical identifier */);
pub struct AuditConclusionId(/* canonical identifier */);
pub struct AuditReportId(/* canonical identifier */);
```

The crate shall not introduce another general identifier generator, Money implementation, cryptographic library or calendar engine.

### 8\. Audit context

```text
src/context/
├── mod.rs
├── book_context.rs
├── organisation_context.rs
├── engagement_context.rs
├── auditor_context.rs
├── auditee_context.rs
├── jurisdiction_context.rs
├── accounting_context.rs
├── regulatory_context.rs
├── assurance_context.rs
├── temporal_context.rs
├── evidence_context.rs
├── confidentiality_context.rs
└── execution_context.rs
```

Every audit operation shall identify its applicable scope, authorised actor, engagement, criteria, effective date and evidence boundary.

An auditor authorised to examine one Book shall not automatically gain access to every Book owned by the organisation.

### 9\. Audit registry

```text
src/registry/
├── mod.rs
├── audit_type.rs
├── audit_type_registry.rs
├── assurance_type.rs
├── assurance_registry.rs
├── methodology.rs
├── methodology_registry.rs
├── procedure_registry.rs
├── assertion_registry.rs
├── severity_registry.rs
├── criteria_registry.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── registration.rs
│   ├── activation.rs
│   ├── versioning.rs
│   ├── deprecation.rs
│   └── retirement.rs
│
└── extensions/
    ├── mod.rs
    ├── organisation_profile.rs
    ├── jurisdiction_profile.rs
    ├── industry_profile.rs
    └── custom_methodology.rs
```

The existing four audit types shall become initial registered audit families rather than permanent hardcoded limits.

New audit types shall be introduced through validated definitions and approved procedure contracts.

### 10\. Audit governance

```text
src/governance/
├── mod.rs
├── audit_charter.rs
├── audit_mandate.rs
├── audit_authority.rs
├── audit_committee_reference.rs
├── oversight_reference.rs
├── accountability.rs
├── responsibility_assignment.rs
├── engagement_acceptance.rs
├── engagement_continuance.rs
├── escalation_policy.rs
├── approval_requirements.rs
├── governance_assessment.rs
└── governance_evidence.rs
```

Audit shall manage audit-specific governance requirements.

General organisational governance, legal identities and permission administration shall remain with their authoritative components.

### 11\. Auditor independence

```text
src/independence/
├── mod.rs
├── independence_assessment.rs
├── independence_declaration.rs
├── conflict_of_interest.rs
├── financial_interest_reference.rs
├── related_party_reference.rs
├── previous_service_reference.rs
├── auditor_rotation.rs
├── engagement_eligibility.rs
│
├── threats/
│   ├── mod.rs
│   ├── self_interest.rs
│   ├── self_review.rs
│   ├── advocacy.rs
│   ├── familiarity.rs
│   ├── intimidation.rs
│   └── custom_threat.rs
│
└── safeguards/
    ├── mod.rs
    ├── safeguard_definition.rs
    ├── safeguard_assessment.rs
    ├── independent_review.rs
    └── unresolved_threat.rs
```

The system shall identify and document independence threats.

An individual responsible for preparing a financial record must not automatically be authorised to independently approve the audit of that same record.

Professional independence assessments shall remain subject to applicable ethical requirements and authorised human judgement.

### 12\. Ethics

```text
src/ethics/
├── mod.rs
├── ethical_requirement_reference.rs
├── professional_integrity.rs
├── objectivity.rs
├── confidentiality.rs
├── professional_competence.rs
├── professional_scepticism.rs
├── due_care.rs
├── ethical_declaration.rs
├── ethical_breach.rs
└── ethical_review.rs
```

Audit shall preserve declarations, assessments and supporting evidence.

It shall not claim that software can independently establish a person's professional competence or ethical fitness.

### 13\. Audit engagements

The existing `engagement.rs` shall be expanded into a structured module.

```text
src/engagement/
├── mod.rs
├── engagement.rs
├── engagement_definition.rs
├── engagement_type.rs
├── engagement_registry.rs
├── engagement_version.rs
├── engagement_terms.rs
├── engagement_letter.rs
├── engagement_objective.rs
├── engagement_scope.rs
├── engagement_period.rs
├── engagement_budget.rs
├── engagement_team.rs
├── engagement_status.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── proposed.rs
│   ├── acceptance.rs
│   ├── planning.rs
│   ├── authorisation.rs
│   ├── execution.rs
│   ├── review.rs
│   ├── completion.rs
│   ├── issuance.rs
│   ├── archiving.rs
│   ├── suspension.rs
│   ├── cancellation.rs
│   └── reopening.rs
│
├── participants/
│   ├── mod.rs
│   ├── auditor_reference.rs
│   ├── engagement_partner.rs
│   ├── audit_manager.rs
│   ├── audit_team_member.rs
│   ├── independent_reviewer.rs
│   ├── specialist_reference.rs
│   └── auditee_reference.rs
│
└── legacy/
    ├── mod.rs
    ├── legacy_engagement.rs
    ├── legacy_finding.rs
    └── compatibility_adapter.rs
```

### 13.1 Engagement lifecycle

Proposed

Define the proposed engagement.

Accepted

Evaluate eligibility, independence and terms.

Planned

Approve scope, risks, materiality and procedures.

Authorised

Obtain required engagement approvals.

In progress

Perform procedures and collect evidence.

Under review

Review working papers, findings and conclusions.

Completed

Resolve required completion conditions.

Issued

Release the authorised audit report.

Archived

Preserve the completed engagement and evidence.

Transitions shall be governed by explicit prerequisites.

Suspension, cancellation, reopening and report amendment shall require separately defined authority and evidence.

An engagement shall not become completed merely because a caller supplies the word `completed`.

### 14\. Audit planning

```text
src/planning/
├── mod.rs
├── audit_plan.rs
├── audit_strategy.rs
├── planning_context.rs
├── planning_assumptions.rs
├── preliminary_assessment.rs
├── entity_understanding.rs
├── industry_understanding.rs
├── regulatory_understanding.rs
├── prior_audit_reference.rs
├── audit_universe.rs
├── audit_priority.rs
├── resource_plan.rs
├── procedure_plan.rs
├── sampling_plan_reference.rs
├── specialist_plan.rs
├── timetable.rs
├── planning_review.rs
├── plan_approval.rs
└── plan_revision.rs
```

Planning shall support individual engagements and organisation-wide audit programmes.

The existing pure planning calculations in `compliance.rs` shall be reconciled with this module.

Caller-supplied assumptions must remain distinguishable from verified organisational information.

### 15\. Audit scope

```text
src/scope/
├── mod.rs
├── audit_scope.rs
├── scope_definition.rs
├── scope_boundary.rs
├── included_book.rs
├── included_entity.rs
├── included_process.rs
├── included_account.rs
├── included_period.rs
├── excluded_subject.rs
├── scope_limitation.rs
├── scope_revision.rs
└── scope_validation.rs
```

Audit scope shall define what is being examined and what is excluded.

Scope limitations must remain visible throughout the engagement and in the applicable conclusion.

### 16\. Audit objectives and criteria

```text
src/objectives/
├── mod.rs
├── audit_objective.rs
├── objective_definition.rs
├── objective_mapping.rs
├── objective_priority.rs
├── objective_completion.rs
└── objective_evidence.rs

src/criteria/
├── mod.rs
├── audit_criterion.rs
├── criteria_set.rs
├── standard_reference.rs
├── regulation_reference.rs
├── policy_reference.rs
├── contractual_reference.rs
├── criteria_applicability.rs
├── criteria_suitability.rs
├── criteria_version.rs
└── criteria_evidence.rs
```

Every audit conclusion shall identify the criteria against which the subject matter was evaluated.

A finding shall not be classified as noncompliance without identifying the applicable requirement or explaining the basis of the assessment.

### 17\. Financial assertions

```text
src/assertions/
├── mod.rs
├── assertion.rs
├── assertion_definition.rs
├── assertion_registry.rs
├── assertion_mapping.rs
│
├── transactions/
│   ├── mod.rs
│   ├── occurrence.rs
│   ├── completeness.rs
│   ├── accuracy.rs
│   ├── cutoff.rs
│   ├── classification.rs
│   └── presentation.rs
│
├── balances/
│   ├── mod.rs
│   ├── existence.rs
│   ├── rights_and_obligations.rs
│   ├── completeness.rs
│   ├── valuation_and_allocation.rs
│   ├── classification.rs
│   └── presentation.rs
│
└── disclosures/
    ├── mod.rs
    ├── occurrence.rs
    ├── completeness.rs
    ├── accuracy.rs
    ├── understandability.rs
    └── presentation.rs
```

Assertions shall be mapped to applicable standards and audit procedures.

For example:

| Assertion              | Illustrative audit procedure                       |
| ---------------------- | -------------------------------------------------- |
| Existence              | Physical inspection or independent confirmation    |
| Completeness           | Trace source documents to recorded transactions    |
| Accuracy               | Recalculate and compare amounts                    |
| Cut-off                | Examine transactions around the reporting boundary |
| Rights and obligations | Inspect contracts and ownership evidence           |
| Valuation              | Examine valuation assumptions and calculations     |
| Presentation           | Assess applicable financial statement disclosures  |

The Accounting crate shall retain ownership of financial statement preparation.

### 18\. Audit materiality

```text
src/materiality/
├── mod.rs
├── materiality_assessment.rs
├── materiality_context.rs
├── materiality_methodology.rs
├── benchmark_selection.rs
├── benchmark_reference.rs
├── benchmark_adjustment.rs
├── overall_materiality.rs
├── performance_materiality.rs
├── specific_materiality.rs
├── clearly_trivial_threshold.rs
├── qualitative_materiality.rs
├── cumulative_misstatement.rs
├── materiality_revision.rs
├── professional_judgement.rs
├── materiality_approval.rs
└── materiality_evidence.rs
```

Audit materiality shall not be governed by one universal percentage.

Possible benchmarks include profit before tax, revenue, total assets, net assets, expenditure and other relevant measures.

### 18.1 Illustrative materiality assessment

### Illustrative audit materiality calculator

Selected financial benchmark (USD)

Overall materiality percentage

5%

Performance materiality percentage

75%

Clearly trivial threshold percentage

5%

Overall materiality

### $50,000.00

Performance materiality

### $37,500.00

Clearly trivial threshold

### $2,500.00

Synthetic illustration. These percentages are not mandatory auditing standards or universally appropriate thresholds.

Every materiality assessment shall preserve its benchmark, methodology, justification, applicable period and approval history.

Qualitatively significant matters shall remain assessable even when their monetary amount is small.

### 19\. Audit risk

```text
src/audit_risk/
├── mod.rs
├── audit_risk_assessment.rs
├── audit_risk_context.rs
├── risk_of_material_misstatement.rs
├── inherent_risk.rs
├── control_risk.rs
├── detection_risk.rs
├── significant_risk.rs
├── fraud_risk_reference.rs
├── estimation_risk.rs
├── financial_statement_level.rs
├── assertion_level.rs
├── risk_response.rs
├── risk_procedure_mapping.rs
├── residual_assessment.rs
├── risk_revision.rs
└── risk_evidence.rs
```

The conventional conceptual audit risk model is:

AR=IR\\times CR\\times DR

Where:

* is audit risk.

* is inherent risk.

* is control risk.

* is detection risk.

This model shall not require auditors to assign fabricated numerical probabilities where a qualitative assessment is more appropriate.

The Risk domain shall retain ownership of general enterprise risk management, risk appetite, exposure modelling and formal financial risk calculations.

Audit shall own engagement-specific assessment of audit risk.

### 20\. Internal controls assessment

```text
src/controls/
├── mod.rs
├── control_reference.rs
├── control_objective.rs
├── control_description.rs
├── control_owner_reference.rs
├── control_population.rs
├── control_frequency.rs
├── control_dependency.rs
├── control_assessment.rs
│
├── classification/
│   ├── mod.rs
│   ├── preventive.rs
│   ├── detective.rs
│   ├── corrective.rs
│   ├── manual.rs
│   ├── automated.rs
│   └── hybrid.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── design_effectiveness.rs
│   ├── implementation_assessment.rs
│   ├── operating_effectiveness.rs
│   ├── control_reliance.rs
│   ├── compensating_control.rs
│   ├── control_deviation.rs
│   └── control_conclusion.rs
│
└── deficiencies/
    ├── mod.rs
    ├── control_deficiency.rs
    ├── significant_deficiency.rs
    ├── material_weakness_reference.rs
    ├── deficiency_aggregation.rs
    └── deficiency_communication.rs
```

Audit shall assess controls, not implement the operational controls belonging to Security, Accounting, Treasury, Inventory or other domains.

### 21\. Audit procedures

```text
src/procedures/
├── mod.rs
├── procedure.rs
├── procedure_definition.rs
├── procedure_registry.rs
├── procedure_objective.rs
├── procedure_scope.rs
├── procedure_assignment.rs
├── procedure_execution.rs
├── procedure_result.rs
├── procedure_exception.rs
├── procedure_review.rs
│
├── methods/
│   ├── mod.rs
│   ├── inspection.rs
│   ├── observation.rs
│   ├── inquiry.rs
│   ├── confirmation.rs
│   ├── recalculation.rs
│   ├── reperformance.rs
│   ├── analytical_procedure.rs
│   ├── walkthrough.rs
│   └── reconciliation.rs
│
└── programmes/
    ├── mod.rs
    ├── audit_programme.rs
    ├── programme_template.rs
    ├── programme_registry.rs
    ├── programme_execution.rs
    ├── programme_revision.rs
    └── programme_completion.rs
```

Audit procedures shall be reusable, versioned and configurable.

A procedure must identify its objective, expected evidence, applicable population, execution methodology, reviewer and conclusion.

### 22\. Audit sampling

The existing `sampling.rs` requires substantial mathematical and architectural correction.

```text
src/sampling/
├── mod.rs
├── sampling_request.rs
├── sampling_plan.rs
├── sampling_objective.rs
├── sampling_method.rs
├── sampling_context.rs
├── sampling_population.rs
├── sampling_unit.rs
├── sampling_risk.rs
├── confidence_level.rs
├── expected_deviation.rs
├── tolerable_deviation.rs
├── expected_misstatement.rs
├── tolerable_misstatement.rs
│
├── statistical/
│   ├── mod.rs
│   ├── attribute_sampling.rs
│   ├── monetary_unit_sampling.rs
│   ├── classical_variables_sampling.rs
│   ├── difference_estimation.rs
│   ├── ratio_estimation.rs
│   ├── mean_per_unit.rs
│   ├── discovery_sampling.rs
│   └── sequential_sampling.rs
│
├── non_statistical/
│   ├── mod.rs
│   ├── judgemental_selection.rs
│   ├── haphazard_selection.rs
│   ├── targeted_selection.rs
│   ├── high_value_selection.rs
│   └── unusual_item_selection.rs
│
├── stratification/
│   ├── mod.rs
│   ├── stratum_definition.rs
│   ├── monetary_stratification.rs
│   ├── risk_stratification.rs
│   ├── proportional_allocation.rs
│   ├── optimal_allocation_reference.rs
│   ├── certainty_items.rs
│   └── stratum_validation.rs
│
├── selection/
│   ├── mod.rs
│   ├── random_selection.rs
│   ├── systematic_selection.rs
│   ├── probability_proportional_to_size.rs
│   ├── selection_seed.rs
│   ├── selection_order.rs
│   ├── selection_manifest.rs
│   └── reproducible_selection.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── sample_evaluation.rs
│   ├── deviation_evaluation.rs
│   ├── misstatement_projection.rs
│   ├── upper_error_limit.rs
│   ├── confidence_bound_reference.rs
│   ├── anomalous_error.rs
│   ├── sampling_uncertainty.rs
│   └── sample_conclusion.rs
│
├── evidence/
│   ├── mod.rs
│   ├── population_snapshot.rs
│   ├── sample_snapshot.rs
│   ├── selection_evidence.rs
│   ├── methodology_evidence.rs
│   └── evaluation_evidence.rs
│
└── legacy/
    ├── mod.rs
    ├── legacy_sample_size.rs
    ├── legacy_confidence.rs
    ├── legacy_stratification.rs
    └── compatibility_adapter.rs
```

### 22.1 Statistical correctness

General probability distributions, quantiles, confidence intervals and random sampling mathematics shall be provided by the Statistics foundation.

Audit shall determine which statistical methodology is appropriate for an audit objective.

For example, an approximate sample-size formula for estimating a population proportion under simple random sampling is:

n_0=\\frac{z^2p(1-p)}{e^2}

With finite population correction:

n=\\frac{Nn_0}{N+n_0-1}

This is not a universal audit attribute sampling formula. Actual control testing may require exact binomial or hypergeometric methods and explicit tolerable deviation and acceptance criteria.

### 22.2 Illustrative sampling calculator

### Illustrative statistical sample sizing

Population size

Confidence level

90%95%99%

Expected population proportion

5%

Margin of error

±3%

Approximate sample size

### 199 items

1.99% of the populationIllustrates proportion estimation with finite population correction, not an approved engagement-specific audit sample.

### 22.3 Sampling invariants

A statistical sample must preserve:

* The complete authorised population definition.

* The population snapshot and effective date.

* The sampling methodology and version.

* The sampling unit and inclusion probabilities.

* The approved sample size.

* The selection seed and algorithm version.

* Selected and excluded items.

* Identified deviations and misstatements.

* Projection methodology and uncertainty.

* Review and approval evidence.

Targeted or judgemental samples must not be presented as statistically representative unless an appropriate methodology establishes that conclusion.

### 23\. Audit populations

```text
src/populations/
├── mod.rs
├── population.rs
├── population_definition.rs
├── population_source.rs
├── population_snapshot.rs
├── population_item.rs
├── population_filter.rs
├── population_partition.rs
├── population_completeness.rs
├── population_reconciliation.rs
├── duplicate_detection.rs
├── excluded_item.rs
├── population_watermark.rs
└── population_validation.rs
```

The sampling population shall reconcile to its authoritative source.

For example, an audit of revenue transactions must establish whether the selected population includes all relevant revenue records, credit notes, reversals and applicable adjustments.

Sampling a silently truncated first 500 records is unacceptable.

### 24\. Tests of controls

```text
src/testing/
├── mod.rs
├── control_test.rs
├── test_definition.rs
├── test_objective.rs
├── test_execution.rs
├── test_evidence.rs
├── test_exception.rs
├── test_deviation.rs
├── test_result.rs
├── test_reperformance.rs
├── test_review.rs
└── test_conclusion.rs
```

Audit shall evaluate whether controls were designed, implemented and operated effectively.

A security policy being present does not prove that it was enforced throughout the audit period.

### 25\. Substantive procedures

```text
src/substantive/
├── mod.rs
├── substantive_procedure.rs
├── substantive_test.rs
├── test_of_details.rs
├── transaction_test.rs
├── balance_test.rs
├── disclosure_test.rs
├── reconciliation_test.rs
├── cutoff_test.rs
├── completeness_test.rs
├── existence_test.rs
├── valuation_test.rs
├── journal_entry_test.rs
├── adjustment_test.rs
└── substantive_conclusion.rs
```

Substantive procedures shall consume authoritative records and evidence.

They must not independently modify financial balances or journal entries.

### 26\. Analytical audit procedures

```text
src/analytical_procedures/
├── mod.rs
├── analytical_procedure.rs
├── expectation_definition.rs
├── expectation_methodology.rs
├── expectation_precision.rs
├── actual_value_reference.rs
├── expected_value_reference.rs
├── acceptable_difference.rs
├── unexpected_relationship.rs
├── variance_investigation.rs
├── corroborating_evidence.rs
├── analytical_conclusion.rs
└── analytical_review.rs
```

Analytics shall calculate applicable performance indicators, ratios, trends and statistical relationships.

Audit shall assess whether those results constitute sufficient appropriate audit evidence.

For example, Analytics may identify an unusual increase in gross margin. Audit shall investigate the supporting revenue, inventory and cost records before reaching a conclusion.

### 27\. Audit evidence

```text
src/evidence/
├── mod.rs
├── evidence.rs
├── evidence_id.rs
├── evidence_definition.rs
├── evidence_type.rs
├── evidence_source.rs
├── evidence_reference.rs
├── evidence_manifest.rs
├── evidence_version.rs
├── evidence_status.rs
│
├── collection/
│   ├── mod.rs
│   ├── collection_request.rs
│   ├── collection_context.rs
│   ├── collection_method.rs
│   ├── collection_timestamp.rs
│   ├── collection_authority.rs
│   └── collection_receipt.rs
│
├── classification/
│   ├── mod.rs
│   ├── documentary.rs
│   ├── electronic.rs
│   ├── physical_observation.rs
│   ├── testimonial.rs
│   ├── external_confirmation.rs
│   ├── analytical.rs
│   └── specialist.rs
│
├── assessment/
│   ├── mod.rs
│   ├── sufficiency.rs
│   ├── appropriateness.rs
│   ├── relevance.rs
│   ├── reliability.rs
│   ├── authenticity.rs
│   ├── completeness.rs
│   ├── independence.rs
│   ├── contradictory_evidence.rs
│   └── evidence_limitation.rs
│
└── relationships/
    ├── mod.rs
    ├── assertion_evidence.rs
    ├── procedure_evidence.rs
    ├── finding_evidence.rs
    ├── conclusion_evidence.rs
    └── corroboration.rs
```

Evidence shall support documents, transaction references, contracts, photographs, confirmations, digital signatures, observations and specialist reports.

General file storage, OCR, multimodal extraction and document processing shall remain outside Audit.

An OCR extraction shall be linked to its original document and shall not automatically be treated as verified evidence.

### 28\. External confirmations

```text
src/confirmations/
├── mod.rs
├── confirmation_request.rs
├── confirmation_subject.rs
├── confirming_party_reference.rs
├── confirmation_authority.rs
├── confirmation_channel_reference.rs
├── positive_confirmation.rs
├── negative_confirmation.rs
├── confirmation_response.rs
├── response_authentication.rs
├── non_response.rs
├── confirmation_exception.rs
├── alternative_procedure.rs
├── confirmation_reconciliation.rs
└── confirmation_evidence.rs
```

External confirmations may cover bank balances, receivables, payables, loans, investments, legal obligations and custody arrangements.

Audit shall control the confirmation process and evidence assessment.

Communication delivery shall remain with the appropriate communication infrastructure.

### 29\. Working papers

```text
src/working_papers/
├── mod.rs
├── working_paper.rs
├── working_paper_definition.rs
├── working_paper_index.rs
├── working_paper_reference.rs
├── working_paper_template.rs
├── working_paper_revision.rs
├── working_paper_attachment.rs
├── cross_reference.rs
├── preparer_reference.rs
├── reviewer_reference.rs
├── preparation_signoff.rs
├── review_signoff.rs
├── review_note.rs
├── review_note_resolution.rs
├── working_paper_lock.rs
└── working_paper_archive.rs
```

Working papers shall be independently identifiable and versioned.

A completed working paper must not be silently overwritten after review.

Subsequent amendments shall preserve the original version, amendment reason, authorised actor and review history.

### 30\. Audit documentation

```text
src/documentation/
├── mod.rs
├── audit_file.rs
├── permanent_file.rs
├── current_file.rs
├── file_index.rs
├── document_reference.rs
├── documentation_requirement.rs
├── documentation_completeness.rs
├── assembly_deadline.rs
├── final_file_assembly.rs
├── post_assembly_amendment.rs
└── documentation_evidence.rs
```

Audit documentation shall enable an appropriately experienced reviewer to understand the procedures performed, evidence obtained, significant judgements and conclusions reached.

### 31\. Universal audit trail

The audit trail responsibilities currently contained in `compliance.rs` shall be expanded into dedicated modules.

```text
src/trail/
├── mod.rs
├── audit_event.rs
├── event_identity.rs
├── event_definition.rs
├── event_type.rs
├── event_envelope.rs
├── event_schema_version.rs
├── event_scope.rs
├── event_actor.rs
├── event_subject.rs
├── event_action.rs
├── event_outcome.rs
├── event_timestamp.rs
├── event_sequence.rs
├── event_correlation.rs
├── event_causation.rs
│
├── capture/
│   ├── mod.rs
│   ├── capture_contract.rs
│   ├── capture_policy.rs
│   ├── authoritative_event.rs
│   ├── external_event.rs
│   ├── unverified_assertion.rs
│   ├── event_deduplication.rs
│   └── capture_receipt.rs
│
├── categories/
│   ├── mod.rs
│   ├── financial_event.rs
│   ├── accounting_event.rs
│   ├── access_event.rs
│   ├── authorisation_event.rs
│   ├── configuration_event.rs
│   ├── approval_event.rs
│   ├── data_change_event.rs
│   ├── evidence_event.rs
│   ├── export_event.rs
│   └── custom_event.rs
│
└── retrieval/
    ├── mod.rs
    ├── event_query.rs
    ├── event_filter.rs
    ├── event_pagination.rs
    ├── event_stream.rs
    └── event_history.rs
```

### 31.1 Audit event requirements

Every authoritative audit event shall identify, where applicable:

| Field                       | Purpose                                           |
| --------------------------- | ------------------------------------------------- |
| Event identity              | Permanent event reference                         |
| Schema version              | Canonical interpretation                          |
| Organisation and Book scope | Isolation boundary                                |
| Actor reference             | Authoritative identity                            |
| Delegation reference        | Applicable delegated authority                    |
| Action                      | Operation performed                               |
| Subject                     | Affected resource                                 |
| Previous revision           | Prior authoritative state reference               |
| New revision                | Resulting authoritative state reference           |
| Effective time              | When the action applies                           |
| Recording time              | When the event was recorded                       |
| Outcome                     | Success, denial, failure or other defined outcome |
| Authorisation evidence      | Applicable permission decision                    |
| Correlation reference       | Related operations                                |
| Causation reference         | Causal relationship                               |
| Sequence information        | Ordering within the defined stream                |
| Integrity evidence          | Applicable cryptographic verification reference   |

Sensitive state shall be represented by appropriately protected references or minimal evidence rather than automatically copying passwords, keys, credentials or complete private records into audit events.

### 32\. Resource version history

```text
src/resource_versions/
├── mod.rs
├── resource_identity.rs
├── resource_version.rs
├── resource_snapshot.rs
├── version_namespace.rs
├── version_sequence.rs
├── previous_version_reference.rs
├── state_reference.rs
├── state_digest_reference.rs
├── change_reason.rs
├── change_authority.rs
├── version_comparison.rs
├── version_history.rs
├── historical_reconstruction.rs
└── version_verification.rs
```

Resource identity shall include the applicable namespace, resource type, organisation and Book scope.

Two different resource types sharing the same textual identifier must not accidentally share one version history.

Audit shall consume authoritative resource revisions rather than implement a second version-control system for every domain.

### 33\. Data lineage

```text
src/lineage/
├── mod.rs
├── lineage_graph.rs
├── lineage_node.rs
├── lineage_edge.rs
├── lineage_relationship.rs
├── source_reference.rs
├── transformation_reference.rs
├── derivation_reference.rs
├── causation_reference.rs
├── correlation_reference.rs
├── lineage_query.rs
├── lineage_traversal.rs
├── lineage_completeness.rs
├── lineage_verification.rs
└── lineage_export.rs
```

Lineage shall support tracing financial information from original source evidence through accounting recognition, ledger recording, analytical processing and final reporting.

Original invoice or source document

Authorised economic event

Accounting recognition

Ledger journal and postings

Financial statement balance

Analytical or audit procedure

Audit evidence and conclusion

General graph storage and traversal algorithms shall remain with applicable shared infrastructure.

Audit shall own the evidential interpretation of lineage.

### 34\. Audit integrity

```text
src/integrity/
├── mod.rs
├── integrity_context.rs
├── integrity_policy.rs
├── canonical_evidence_contract.rs
├── digest_reference.rs
├── signature_reference.rs
├── sequence_contract.rs
├── predecessor_reference.rs
├── stream_identity.rs
├── integrity_manifest.rs
│
├── checkpoints/
│   ├── mod.rs
│   ├── checkpoint.rs
│   ├── checkpoint_manifest.rs
│   ├── trusted_checkpoint.rs
│   ├── checkpoint_signature.rs
│   ├── checkpoint_anchor.rs
│   └── checkpoint_verification.rs
│
└── assessment/
    ├── mod.rs
    ├── missing_event.rs
    ├── duplicate_event.rs
    ├── sequence_gap.rs
    ├── sequence_conflict.rs
    ├── modified_event.rs
    ├── invalid_signature.rs
    ├── untrusted_checkpoint.rs
    ├── incomplete_history.rs
    └── integrity_assessment.rs
```

### 34.1 Integrity guarantees

| Threat                  | Required detection or protection                            |
| ----------------------- | ----------------------------------------------------------- |
| Event content modified  | Canonical digest verification                               |
| Event deleted           | Sequence and trusted checkpoint verification                |
| Event inserted          | Authenticated ordering and sequence verification            |
| Event duplicated        | Permanent identity and idempotency                          |
| Events reordered        | Authenticated predecessor and ordering evidence             |
| Entire history replaced | Independent trusted checkpoints                             |
| Actor impersonated      | Authoritative identity and signature evidence               |
| Timestamp manipulated   | Recording-time evidence and applicable trusted time sources |
| Evidence substituted    | Content-bound evidence references                           |
| Cross-Book substitution | Authenticated scope binding                                 |

Cryptographic algorithms, signing keys, canonical serialization and secure key storage shall remain with approved cryptographic and security infrastructure.

Audit shall define the integrity requirements and assess the resulting evidence.

Audit shall not implement another financial ledger hash chain.

### 35\. Independent verification

```text
src/verification/
├── mod.rs
├── verification_request.rs
├── verification_context.rs
├── verification_scope.rs
├── verification_policy.rs
├── verification_result.rs
│
├── ledger/
│   ├── mod.rs
│   ├── ledger_integrity_reference.rs
│   ├── journal_verification_reference.rs
│   ├── balance_reconciliation.rs
│   ├── posting_evidence.rs
│   └── ledger_checkpoint_reference.rs
│
├── evidence/
│   ├── mod.rs
│   ├── evidence_integrity.rs
│   ├── evidence_authenticity.rs
│   ├── evidence_completeness.rs
│   └── evidence_reproducibility.rs
│
├── trail/
│   ├── mod.rs
│   ├── event_verification.rs
│   ├── sequence_verification.rs
│   ├── checkpoint_verification.rs
│   └── history_verification.rs
│
└── independent/
    ├── mod.rs
    ├── verification_package.rs
    ├── verification_manifest.rs
    ├── verification_input.rs
    ├── verification_procedure.rs
    ├── verification_limitation.rs
    └── verification_report.rs
```

An authorised independent verifier shall be able to verify an exported audit evidence package without compulsory access to Vimbai's central infrastructure.

The package must identify which claims can be verified cryptographically and which depend on external evidence or professional judgement.

### 36\. Compliance assessment

The existing `compliance.rs` shall retain audit-related compliance responsibilities while its unrelated responsibilities move into the appropriate modules.

```text
src/compliance/
├── mod.rs
├── compliance_assessment.rs
├── compliance_context.rs
├── compliance_requirement.rs
├── compliance_criteria.rs
├── compliance_obligation_reference.rs
├── compliance_status.rs
├── compliance_evidence.rs
├── compliance_exception.rs
├── compliance_gap.rs
│
├── assessment/
│   ├── mod.rs
│   ├── requirement_mapping.rs
│   ├── applicability_assessment.rs
│   ├── evidence_assessment.rs
│   ├── control_assessment.rs
│   ├── obligation_assessment.rs
│   ├── unresolved_requirement.rs
│   └── assessment_conclusion.rs
│
├── monitoring/
│   ├── mod.rs
│   ├── compliance_monitoring.rs
│   ├── requirement_change.rs
│   ├── evidence_expiry.rs
│   ├── reassessment_request.rs
│   └── compliance_history.rs
│
└── legacy/
    ├── mod.rs
    ├── legacy_event.rs
    ├── legacy_version.rs
    ├── legacy_assessment.rs
    └── compatibility_adapter.rs
```

Compliance status shall distinguish:

| Status                | Meaning                                        |
| --------------------- | ---------------------------------------------- |
| Compliant             | Applicable requirement assessed and supported  |
| Partially compliant   | Some applicable requirements remain unmet      |
| Noncompliant          | Evidence establishes a requirement was not met |
| Not applicable        | Requirement does not apply                     |
| Not assessed          | No assessment has been completed               |
| Insufficient evidence | Assessment cannot establish a conclusion       |
| Disputed              | Evidence or interpretation remains disputed    |
| Expired assessment    | Previous assessment requires renewal           |

Missing evidence shall never automatically produce a compliant result.

### 37\. Regulatory audit

```text
src/regulatory/
├── mod.rs
├── regulatory_authority_reference.rs
├── regulatory_requirement_reference.rs
├── jurisdiction_reference.rs
├── regulatory_scope.rs
├── regulatory_assessment.rs
├── regulatory_filing_reference.rs
├── regulatory_deadline_reference.rs
├── regulatory_exception.rs
├── regulatory_change_assessment.rs
├── regulatory_inspection.rs
└── regulatory_evidence.rs
```

The Standards and Jurisdiction foundations shall retain ownership of applicable reference definitions.

Audit shall assess compliance against identified requirements.

It shall not independently invent regulatory obligations or certify legal compliance.

### 38\. Financial statement audit

```text
src/financial_audit/
├── mod.rs
├── financial_audit.rs
├── financial_statement_reference.rs
├── accounting_framework_reference.rs
├── trial_balance_reference.rs
├── financial_statement_assertions.rs
├── financial_statement_reconciliation.rs
│
├── financial_position/
│   ├── mod.rs
│   ├── assets.rs
│   ├── liabilities.rs
│   ├── equity.rs
│   ├── provisions.rs
│   └── financial_instruments.rs
│
├── financial_performance/
│   ├── mod.rs
│   ├── revenue.rs
│   ├── expenditure.rs
│   ├── cost_of_sales.rs
│   ├── finance_costs.rs
│   ├── taxation.rs
│   └── other_comprehensive_income.rs
│
├── cash_flows/
│   ├── mod.rs
│   ├── operating_activities.rs
│   ├── investing_activities.rs
│   └── financing_activities.rs
│
└── disclosures/
    ├── mod.rs
    ├── disclosure_completeness.rs
    ├── accounting_policy_disclosures.rs
    ├── significant_judgements.rs
    ├── estimation_uncertainty.rs
    └── disclosure_assessment.rs
```

Financial Audit shall assess financial statements prepared by Accounting.

It shall not prepare a competing authoritative financial statement engine.

### 39\. Internal and external audit

```text
src/internal_audit/
├── mod.rs
├── internal_audit_programme.rs
├── audit_universe.rs
├── risk_based_plan.rs
├── governance_assessment.rs
├── internal_control_assessment.rs
├── management_response.rs
├── audit_committee_communication.rs
└── internal_audit_follow_up.rs

src/external_audit/
├── mod.rs
├── external_engagement.rs
├── engagement_acceptance.rs
├── independence_assessment.rs
├── external_evidence.rs
├── component_auditor_reference.rs
├── specialist_reference.rs
├── engagement_completion.rs
└── external_report_authorisation.rs
```

Internal and external audit shall share the common engagement, evidence, procedure and review infrastructure.

They must not become independent duplicate audit engines.

### 40\. Forensic audit

```text
src/forensic/
├── mod.rs
├── forensic_engagement.rs
├── investigation_objective.rs
├── investigation_scope.rs
├── forensic_evidence.rs
├── transaction_reconstruction.rs
├── financial_relationship_analysis.rs
├── fund_flow_reference.rs
├── chronology.rs
├── conflicting_evidence.rs
├── alternative_explanation.rs
├── loss_estimation_reference.rs
├── forensic_finding.rs
└── forensic_report.rs
```

Forensic Audit shall support evidence preservation, transaction reconstruction and authorised investigations.

It shall distinguish facts, allegations, analytical indicators, hypotheses and established findings.

No individual shall be classified as guilty merely because a statistical anomaly was detected.

### 41\. Fraud examination

```text
src/fraud_examination/
├── mod.rs
├── fraud_indicator_reference.rs
├── allegation.rs
├── allegation_assessment.rs
├── examination_plan.rs
├── suspected_irregularity.rs
├── journal_entry_examination.rs
├── duplicate_transaction_examination.rs
├── related_party_examination.rs
├── management_override_assessment.rs
├── evidence_corroboration.rs
├── financial_impact_reference.rs
├── examination_conclusion.rs
└── referral_reference.rs
```

Analytics and Intelligence may identify unusual patterns.

Security may identify unauthorised activity.

Audit shall investigate and assess the supporting evidence within an authorised engagement.

Legal determinations and criminal adjudication shall remain outside the crate.

### 42\. Operational and performance audit

```text
src/operational_audit/
├── mod.rs
├── operational_scope.rs
├── process_assessment.rs
├── process_walkthrough.rs
├── resource_utilisation_assessment.rs
├── operational_control_assessment.rs
├── operational_exception.rs
└── operational_conclusion.rs

src/performance_audit/
├── mod.rs
├── performance_criteria.rs
├── economy_assessment.rs
├── efficiency_assessment.rs
├── effectiveness_assessment.rs
├── outcome_assessment.rs
├── performance_indicator_reference.rs
├── benchmark_reference.rs
└── performance_conclusion.rs
```

Performance Audit shall consume analytical measurements from Analytics.

Audit shall assess their reliability, relevance and suitability as evidence.

### 43\. Technology and security audit

```text
src/technology_audit/
├── mod.rs
├── technology_scope.rs
├── system_inventory_reference.rs
├── technology_governance.rs
├── change_management_assessment.rs
├── development_control_assessment.rs
├── deployment_control_assessment.rs
├── backup_assessment.rs
├── recovery_assessment.rs
├── availability_assessment.rs
├── application_control_assessment.rs
├── data_integrity_assessment.rs
└── technology_conclusion.rs

src/security_audit/
├── mod.rs
├── security_scope.rs
├── identity_control_assessment.rs
├── authentication_assessment.rs
├── authorisation_assessment.rs
├── access_review.rs
├── segregation_of_duties.rs
├── privileged_access_assessment.rs
├── cryptographic_control_assessment.rs
├── incident_response_assessment.rs
├── data_protection_assessment.rs
├── zero_trust_assessment.rs
├── vulnerability_evidence_reference.rs
└── security_conclusion.rs
```

Security shall enforce security policies.

Audit shall assess whether those policies and controls are appropriate and operating effectively.

Audit shall not implement another authentication, RBAC, ABAC, encryption or intrusion detection engine.

### 44\. Public-sector audit

```text
src/public_sector/
├── mod.rs
├── government_audit.rs
├── public_accountability.rs
├── public_funds_assessment.rs
├── appropriation_assessment.rs
├── budget_execution_assessment.rs
├── public_debt_assessment.rs
├── public_asset_assessment.rs
├── procurement_assessment.rs
├── programme_assessment.rs
├── public_service_assessment.rs
├── grant_assessment.rs
├── fiscal_reporting_assessment.rs
├── legislative_mandate_reference.rs
└── public_sector_conclusion.rs
```

Public-sector Audit shall support national governments, regional governments, municipalities, public agencies, state-owned enterprises and international institutions.

Applicable IPSAS, national legislation and public-sector auditing standards shall be identified through versioned references.

### 45\. Procurement audit

```text
src/procurement_audit/
├── mod.rs
├── procurement_scope.rs
├── procurement_policy_reference.rs
├── requisition_assessment.rs
├── tender_assessment.rs
├── supplier_selection_assessment.rs
├── conflict_of_interest_assessment.rs
├── contract_award_assessment.rs
├── purchase_order_assessment.rs
├── goods_receipt_assessment.rs
├── invoice_matching_assessment.rs
├── payment_authorisation_assessment.rs
└── procurement_conclusion.rs
```

Procurement administration shall remain with its appropriate operational authority.

Audit shall assess procurement evidence and controls.

### 46\. Taxation audit

```text
src/taxation_audit/
├── mod.rs
├── tax_audit_scope.rs
├── tax_registration_reference.rs
├── tax_obligation_reference.rs
├── tax_return_assessment.rs
├── tax_calculation_reference.rs
├── tax_payment_assessment.rs
├── withholding_tax_assessment.rs
├── indirect_tax_assessment.rs
├── income_tax_assessment.rs
├── deferred_tax_assessment.rs
├── transfer_pricing_evidence.rs
├── tax_reconciliation.rs
└── taxation_conclusion.rs
```

Taxation shall retain ownership of tax calculations and statutory tax treatment.

Audit shall verify and assess the resulting information.

### 47\. Payroll audit

```text
src/payroll_audit/
├── mod.rs
├── payroll_population.rs
├── employee_existence_assessment.rs
├── employment_terms_assessment.rs
├── salary_assessment.rs
├── overtime_assessment.rs
├── allowance_assessment.rs
├── deduction_assessment.rs
├── benefits_assessment.rs
├── payroll_authorisation.rs
├── payroll_reconciliation.rs
└── payroll_conclusion.rs
```

Payroll Audit shall protect employee confidentiality and enforce field-level access restrictions.

Payroll calculation and employee administration shall remain outside Audit.

### 48\. Inventory audit

```text
src/inventory_audit/
├── mod.rs
├── inventory_population.rs
├── physical_count_plan.rs
├── count_observation.rs
├── test_count.rs
├── count_reconciliation.rs
├── inventory_existence.rs
├── inventory_completeness.rs
├── inventory_ownership.rs
├── inventory_condition.rs
├── inventory_cutoff.rs
├── inventory_valuation_reference.rs
├── obsolete_inventory_assessment.rs
└── inventory_conclusion.rs
```

Inventory shall own authoritative stock quantities and movements.

Audit shall record independent observations and assess discrepancies.

A physical count discrepancy shall produce an audit finding or proposed adjustment, not an automatic unauthorised inventory modification.

### 49\. Asset and liability audit

```text
src/asset_audit/
├── mod.rs
├── asset_population.rs
├── asset_existence.rs
├── asset_ownership.rs
├── asset_condition.rs
├── asset_acquisition.rs
├── asset_disposal.rs
├── depreciation_assessment.rs
├── impairment_assessment.rs
├── valuation_evidence.rs
└── asset_conclusion.rs

src/liability_audit/
├── mod.rs
├── liability_population.rs
├── liability_completeness.rs
├── obligation_existence.rs
├── contractual_evidence.rs
├── unrecorded_liability_search.rs
├── maturity_assessment.rs
├── provision_assessment.rs
├── contingent_liability_assessment.rs
└── liability_conclusion.rs
```

Assets and Liabilities shall retain responsibility for authoritative administration.

Accounting and Valuation shall retain applicable recognition and measurement responsibilities.

### 50\. Investment audit

```text
src/investment_audit/
├── mod.rs
├── investment_population.rs
├── instrument_reference.rs
├── holding_existence.rs
├── ownership_assessment.rs
├── custody_confirmation.rs
├── acquisition_assessment.rs
├── disposal_assessment.rs
├── investment_income_assessment.rs
├── fair_value_assessment.rs
├── impairment_assessment.rs
├── performance_evidence.rs
└── investment_conclusion.rs
```

Financial Instruments shall define instruments.

Investment shall administer holdings and portfolios.

Valuation shall provide applicable economic measurements.

Audit shall assess the supporting evidence.

### 51\. Treasury audit

```text
src/treasury_audit/
├── mod.rs
├── treasury_population.rs
├── cash_existence.rs
├── bank_confirmation.rs
├── bank_reconciliation_assessment.rs
├── funding_assessment.rs
├── debt_assessment.rs
├── interest_assessment.rs
├── foreign_exchange_assessment.rs
├── treasury_control_assessment.rs
├── covenant_assessment.rs
└── treasury_conclusion.rs
```

Treasury Audit shall not initiate payments, borrowing, investments or currency exchanges.

### 52\. Insurance audit

```text
src/insurance_audit/
├── mod.rs
├── insurance_population.rs
├── policy_existence.rs
├── premium_completeness.rs
├── premium_recognition_assessment.rs
├── underwriting_control_assessment.rs
├── claims_existence.rs
├── claims_completeness.rs
├── claims_settlement_assessment.rs
├── reserve_assessment.rs
├── reinsurance_assessment.rs
├── actuarial_evidence_reference.rs
├── insurance_disclosure_assessment.rs
└── insurance_conclusion.rs
```

Insurance shall own policy, underwriting and claims administration.

Actuarial shall own specialised actuarial mathematics.

Audit shall assess whether applicable insurance and actuarial evidence is sufficient and appropriate.

### 53\. Pension audit

```text
src/pension_audit/
├── mod.rs
├── pension_scheme_reference.rs
├── participant_population.rs
├── contribution_completeness.rs
├── contribution_accuracy.rs
├── benefit_payment_assessment.rs
├── pension_asset_assessment.rs
├── pension_obligation_assessment.rs
├── actuarial_assumption_assessment.rs
├── funding_assessment.rs
├── pension_disclosure_assessment.rs
└── pension_conclusion.rs
```

Pensions shall own scheme administration.

Actuarial shall own benefit projections, mortality and longevity calculations.

Accounting shall own applicable pension recognition and disclosure.

Audit shall assess the evidence supporting those results.

### 54\. Actuarial assurance

```text
src/actuarial_assurance/
├── mod.rs
├── actuarial_assurance_engagement.rs
├── actuarial_model_reference.rs
├── actuarial_specialist_reference.rs
├── specialist_competence_assessment.rs
├── specialist_objectivity_assessment.rs
├── actuarial_data_assessment.rs
├── assumption_assessment.rs
├── methodology_assessment.rs
├── model_validation_reference.rs
├── calculation_reperformance.rs
├── experience_analysis_reference.rs
├── sensitivity_analysis_reference.rs
├── uncertainty_assessment.rs
├── actuarial_evidence.rs
└── actuarial_assurance_conclusion.rs
```

Audit shall be capable of assessing evidence involving:

| Actuarial subject          | Audit responsibility                        |
| -------------------------- | ------------------------------------------- |
| Mortality assumptions      | Assess suitability and supporting evidence  |
| Longevity assumptions      | Assess methodology and uncertainty          |
| Insurance reserves         | Assess data, models and resulting estimates |
| Claims development         | Examine completeness and methodology        |
| Pension obligations        | Assess inputs and specialist calculations   |
| Discount rates             | Assess supporting market evidence           |
| Expected future cash flows | Assess assumptions and calculation evidence |
| Actuarial model changes    | Examine authorisation and impact            |
| Sensitivity analysis       | Evaluate exposure to material assumptions   |

Audit shall not implement mortality tables, insurance reserving algorithms, pension actuarial models or general probability distributions.

Those responsibilities remain with Actuarial, Statistics, Financial Mathematics and Valuation.

### 55\. Environmental audit

```text
src/environmental_audit/
├── mod.rs
├── environmental_scope.rs
├── environmental_obligation_reference.rs
├── emission_evidence.rs
├── water_usage_evidence.rs
├── energy_usage_evidence.rs
├── waste_evidence.rs
├── natural_resource_evidence.rs
├── remediation_obligation_assessment.rs
├── environmental_control_assessment.rs
├── environmental_compliance_assessment.rs
└── environmental_conclusion.rs
```

Environmental shall own environmental measurements, resources and obligations.

Audit shall assess their reliability and applicable compliance.

### 56\. Sustainability assurance

```text
src/sustainability_assurance/
├── mod.rs
├── sustainability_engagement.rs
├── sustainability_criteria.rs
├── sustainability_materiality.rs
├── sustainability_disclosure_reference.rs
├── emission_disclosure_assessment.rs
├── climate_risk_reference.rs
├── value_chain_evidence.rs
├── sustainability_estimate_assessment.rs
├── sustainability_control_assessment.rs
├── assurance_level.rs
└── sustainability_conclusion.rs
```

Sustainability assurance shall support applicable financial and nonfinancial sustainability reporting frameworks.

Limited assurance and reasonable assurance shall remain distinguishable.

### 57\. Grant, project and contract audit

```text
src/grant_audit/
├── mod.rs
├── grant_reference.rs
├── funding_conditions.rs
├── eligible_expenditure_assessment.rs
├── restricted_fund_assessment.rs
├── beneficiary_evidence.rs
├── programme_delivery_assessment.rs
└── grant_conclusion.rs

src/project_audit/
├── mod.rs
├── project_reference.rs
├── project_governance_assessment.rs
├── project_budget_assessment.rs
├── project_expenditure_assessment.rs
├── milestone_evidence.rs
├── completion_assessment.rs
└── project_conclusion.rs

src/contract_audit/
├── mod.rs
├── contract_reference.rs
├── contractual_criteria.rs
├── obligation_assessment.rs
├── contractual_performance.rs
├── payment_condition_assessment.rs
├── covenant_assessment.rs
├── breach_evidence.rs
└── contract_conclusion.rs
```

These modules shall consume authoritative grant, project and contractual information without maintaining competing administration systems.

### 58\. Group and multinational audit

```text
src/group_audit/
├── mod.rs
├── group_engagement.rs
├── group_structure_reference.rs
├── component_reference.rs
├── component_significance.rs
├── component_scope.rs
├── component_materiality.rs
├── component_auditor.rs
├── component_instruction.rs
├── component_evidence.rs
├── consolidation_assessment.rs
├── intercompany_assessment.rs
├── group_review.rs
└── group_conclusion.rs
```

Group Audit shall support geographically distributed entities, subsidiaries, branches and component auditors.

Accounting shall retain ownership of consolidation calculations and financial statements.

### 59\. Related-party audit

```text
src/related_parties/
├── mod.rs
├── related_party_reference.rs
├── relationship_evidence.rs
├── related_transaction_population.rs
├── transaction_authorisation.rs
├── unusual_terms_assessment.rs
├── completeness_assessment.rs
├── disclosure_assessment.rs
└── related_party_conclusion.rs
```

Ownership and applicable organisational authorities shall define authoritative ownership relationships.

Audit shall assess related-party completeness, transactions and disclosures.

### 60\. Going concern

```text
src/going_concern/
├── mod.rs
├── going_concern_assessment.rs
├── management_assessment_reference.rs
├── assessment_period.rs
├── liquidity_reference.rs
├── cash_flow_forecast_reference.rs
├── funding_availability_evidence.rs
├── covenant_evidence.rs
├── adverse_condition.rs
├── mitigating_action.rs
├── material_uncertainty.rs
├── disclosure_assessment.rs
└── going_concern_conclusion.rs
```

Going concern shall be assessed using appropriate financial, operational and external evidence.

The crate shall not declare an organisation insolvent solely because a financial ratio falls below a configurable threshold.

### 61\. Subsequent events

```text
src/subsequent_events/
├── mod.rs
├── subsequent_event.rs
├── reporting_date_reference.rs
├── report_date_reference.rs
├── event_discovery_time.rs
├── event_classification_reference.rs
├── management_response.rs
├── accounting_treatment_reference.rs
├── disclosure_assessment.rs
├── post_issuance_event.rs
└── subsequent_event_conclusion.rs
```

Accounting shall determine the applicable accounting treatment.

Audit shall assess whether relevant subsequent events were identified and appropriately addressed.

### 62\. Accounting estimates

```text
src/estimates/
├── mod.rs
├── estimate_reference.rs
├── estimation_methodology.rs
├── estimation_assumptions.rs
├── estimation_data.rs
├── estimation_uncertainty.rs
├── management_bias_assessment.rs
├── retrospective_review.rs
├── independent_estimate_reference.rs
├── specialist_evidence.rs
├── sensitivity_reference.rs
└── estimate_conclusion.rs
```

Audit shall assess estimates involving impairment, provisions, fair value, expected credit losses, insurance reserves, pension obligations and other uncertain financial measurements.

The underlying valuation and actuarial calculations shall remain with their authoritative foundations.

### 63\. Misstatements

```text
src/misstatements/
├── mod.rs
├── misstatement.rs
├── misstatement_type.rs
├── misstatement_register.rs
├── affected_assertion.rs
├── affected_account_reference.rs
├── factual_misstatement.rs
├── judgemental_misstatement.rs
├── projected_misstatement.rs
├── monetary_effect.rs
├── qualitative_effect.rs
├── cumulative_effect.rs
├── corrected_misstatement.rs
├── uncorrected_misstatement.rs
├── management_response.rs
├── adjustment_request.rs
├── materiality_assessment.rs
└── misstatement_conclusion.rs
```

An audit misstatement may produce a proposed accounting adjustment.

Only authorised Accounting and Ledger operations shall create the corresponding financial records.

### 64\. Audit findings

The findings currently stored inside engagement records shall become independently identifiable audit records.

```text
src/findings/
├── mod.rs
├── finding.rs
├── finding_id.rs
├── finding_registry.rs
├── finding_type.rs
├── finding_category.rs
├── finding_severity.rs
├── finding_status.rs
├── finding_condition.rs
├── finding_criteria.rs
├── finding_cause.rs
├── finding_effect.rs
├── finding_evidence.rs
├── finding_risk_reference.rs
├── finding_owner_reference.rs
├── finding_revision.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── draft.rs
│   ├── validation.rs
│   ├── review.rs
│   ├── communication.rs
│   ├── management_response.rs
│   ├── remediation.rs
│   ├── verification.rs
│   ├── closure.rs
│   └── reopening.rs
│
└── classification/
    ├── mod.rs
    ├── severity_methodology.rs
    ├── impact_assessment.rs
    ├── urgency_assessment.rs
    ├── recurrence_assessment.rs
    └── finding_priority.rs
```

Every material finding shall identify its condition, criteria, cause where established, effect, evidence and recommended response.

Severity shall be assessed using an approved methodology rather than assigned a universal default.

### 65\. Recommendations and remediation

```text
src/recommendations/
├── mod.rs
├── recommendation.rs
├── recommendation_objective.rs
├── recommendation_evidence.rs
├── recommendation_priority.rs
├── recommended_action.rs
├── alternative_action.rs
├── recommendation_acceptance.rs
└── recommendation_revision.rs

src/remediation/
├── mod.rs
├── remediation_plan.rs
├── remediation_action.rs
├── action_owner_reference.rs
├── remediation_deadline.rs
├── remediation_milestone.rs
├── remediation_progress.rs
├── remediation_evidence.rs
├── management_assertion.rs
├── independent_verification.rs
├── effectiveness_retest.rs
├── residual_risk_reference.rs
├── risk_acceptance_reference.rs
└── remediation_closure.rs
```

### 65.1 Finding lifecycle

Finding identified

Evidence validated

Finding reviewed

Management response received

Remediation plan approved

Corrective action implemented

Independent effectiveness verification

Finding closed

Management's statement that a finding has been resolved is not equivalent to independent verification.

The existing direct `remediated` status shall be migrated into an appropriately qualified historical state.

### 66\. Follow-up audit

```text
src/follow_up/
├── mod.rs
├── follow_up_plan.rs
├── finding_reference.rs
├── remediation_reference.rs
├── follow_up_procedure.rs
├── overdue_action.rs
├── recurring_finding.rs
├── effectiveness_assessment.rs
├── escalation_request.rs
├── reopening_request.rs
└── follow_up_conclusion.rs
```

Audit shall support follow-up procedures without requiring the original engagement to be rewritten.

Recurring findings shall retain links to their historical predecessors.

### 67\. Audit conclusions

```text
src/conclusions/
├── mod.rs
├── audit_conclusion.rs
├── conclusion_context.rs
├── objective_conclusion.rs
├── assertion_conclusion.rs
├── procedure_conclusion.rs
├── control_conclusion.rs
├── evidence_sufficiency.rs
├── unresolved_matter.rs
├── scope_limitation.rs
├── contradictory_evidence.rs
├── professional_judgement.rs
├── conclusion_review.rs
└── conclusion_approval.rs
```

An audit conclusion shall identify what was assessed, the criteria, evidence obtained, significant limitations and the reasoning supporting the conclusion.

It shall not be generated merely from the number of open findings.

### 68\. Audit opinions

```text
src/opinions/
├── mod.rs
├── opinion.rs
├── opinion_type.rs
├── opinion_basis.rs
├── opinion_applicability.rs
├── materiality_reference.rs
├── pervasiveness_assessment.rs
├── evidence_limitation.rs
│
├── financial_statement/
│   ├── mod.rs
│   ├── unmodified.rs
│   ├── qualified.rs
│   ├── adverse.rs
│   └── disclaimer.rs
│
├── additional_matters/
│   ├── mod.rs
│   ├── emphasis_of_matter.rs
│   ├── other_matter.rs
│   ├── key_audit_matter.rs
│   └── going_concern_matter.rs
│
└── issuance/
    ├── mod.rs
    ├── opinion_review.rs
    ├── opinion_authorisation.rs
    ├── opinion_signature_reference.rs
    ├── opinion_issuance.rs
    └── opinion_amendment.rs
```

| Financial statement audit opinion | General meaning                                                                             |
| --------------------------------- | ------------------------------------------------------------------------------------------- |
| Unmodified                        | Financial statements are prepared, in all material respects, under the applicable framework |
| Qualified                         | Material but not pervasive misstatement or possible effects of insufficient evidence        |
| Adverse                           | Material and pervasive misstatement                                                         |
| Disclaimer                        | Insufficient appropriate evidence with potentially material and pervasive effects           |

The applicable auditing standards shall govern the precise opinion requirements.

Vimbai may assist with opinion assessment and drafting. It must not automatically issue a statutory audit opinion without the required professional authority and approvals.

### 69\. Audit reporting

```text
src/reporting/
├── mod.rs
├── audit_report.rs
├── audit_report_definition.rs
├── audit_report_version.rs
├── report_scope.rs
├── report_criteria.rs
├── report_methodology.rs
├── report_findings.rs
├── report_conclusions.rs
├── report_opinion_reference.rs
├── report_limitations.rs
├── management_response.rs
├── report_distribution_policy.rs
│
├── types/
│   ├── mod.rs
│   ├── financial_audit_report.rs
│   ├── internal_audit_report.rs
│   ├── compliance_report.rs
│   ├── forensic_report.rs
│   ├── performance_report.rs
│   ├── control_report.rs
│   ├── management_letter.rs
│   └── assurance_report.rs
│
└── issuance/
    ├── mod.rs
    ├── report_review.rs
    ├── report_approval.rs
    ├── report_signature_reference.rs
    ├── report_issuance.rs
    ├── report_withdrawal.rs
    └── report_revision.rs
```

Audit shall own the substantive content of audit reports.

The Reporting crate shall own general document rendering, presentation, distribution and export infrastructure.

### 69.1 Illustrative audit overview

### Audit engagement overview

Synthetic example — not actual Vimbai audit data

Procedures completed

### 84 / 100

Evidence records

### 1,286

Total findings

### 28

Verified closures

### 16 / 28

Findings by severity

Critical

2

High

5

Medium

10

Low

8

Informational

3

Audit opinion not yet issued

Outstanding procedures and evidence require review.

Unlike the existing finding report, every severity category shall reconcile to the total.

### 70\. Review and quality management

```text
src/review/
├── mod.rs
├── review_request.rs
├── review_assignment.rs
├── reviewer_independence.rs
├── procedure_review.rs
├── evidence_review.rs
├── working_paper_review.rs
├── finding_review.rs
├── conclusion_review.rs
├── review_note.rs
├── review_resolution.rs
└── review_signoff.rs

src/quality_management/
├── mod.rs
├── quality_objective.rs
├── quality_risk_reference.rs
├── quality_response.rs
├── engagement_quality_review.rs
├── consultation_reference.rs
├── difference_of_opinion.rs
├── quality_monitoring.rs
├── quality_inspection.rs
├── quality_deficiency.rs
├── root_cause_assessment.rs
├── quality_remediation.rs
└── quality_evidence.rs
```

Audit quality management shall support applicable ISQM and engagement-level quality requirements.

The original preparer shall not automatically satisfy an independent review requirement.

### 71\. Continuous audit

Vimbai shall support continuous audit without requiring organisations to wait until the end of a month, quarter or financial year.

```text
src/continuous_audit/
├── mod.rs
├── continuous_audit_programme.rs
├── continuous_audit_scope.rs
├── monitoring_rule.rs
├── procedure_trigger.rs
├── event_subscription_contract.rs
├── affected_assertion.rs
├── affected_control.rs
├── incremental_procedure.rs
├── continuous_evidence.rs
├── continuous_exception.rs
├── procedure_watermark.rs
├── historical_reassessment.rs
├── continuous_assurance_status.rs
└── continuous_audit_result.rs
```

### 71.1 End-to-end continuous audit architecture

Authorised economic transaction

Entered through an applicable Vimbai Book

Accounting and Ledger Core

Recognition, validation and durable recording

Authoritative committed event

Analytics

Performance and anomalies

Audit

Evidence and procedure evaluation

Findings and assurance status

Versioned results with evidence and source watermarks

Required authoritative audit events shall be captured durably as part of the applicable transaction or transactional outbox contract.

Expensive downstream audit procedures shall not unnecessarily block valid financial transactions.

Where a mandatory security or regulatory control must prevent an operation, that enforcement shall occur through the appropriate authoritative control before commitment.

Continuous monitoring does not automatically establish a completed statutory audit.

### 72\. Monitoring and alerts

```text
src/monitoring/
├── mod.rs
├── monitoring_definition.rs
├── monitoring_scope.rs
├── monitoring_condition.rs
├── monitoring_schedule_reference.rs
├── monitoring_execution.rs
├── monitoring_exception.rs
├── monitoring_watermark.rs
└── monitoring_history.rs

src/alerts/
├── mod.rs
├── audit_alert.rs
├── alert_definition.rs
├── alert_condition.rs
├── alert_severity.rs
├── alert_evidence.rs
├── alert_deduplication.rs
├── alert_escalation.rs
├── alert_acknowledgement.rs
└── notification_request.rs
```

Audit shall evaluate audit-specific monitoring conditions.

General scheduling, notification delivery and communication infrastructure shall remain outside the domain.

### 73\. Investigations and case management

```text
src/investigations/
├── mod.rs
├── investigation.rs
├── investigation_authority.rs
├── investigation_scope.rs
├── investigation_plan.rs
├── investigation_hypothesis.rs
├── evidence_collection.rs
├── interview_reference.rs
├── investigation_chronology.rs
├── investigation_finding.rs
└── investigation_conclusion.rs

src/case_management/
├── mod.rs
├── audit_case.rs
├── case_identity.rs
├── case_classification.rs
├── case_assignment.rs
├── case_access_policy.rs
├── case_evidence.rs
├── case_activity.rs
├── case_status.rs
├── case_review.rs
└── case_closure.rs
```

Investigation access shall be separately controlled from ordinary Book access.

Confidential allegations and whistleblower information shall receive appropriate protection.

### 74\. Chain of custody

```text
src/chain_of_custody/
├── mod.rs
├── custody_record.rs
├── custody_subject.rs
├── custody_holder_reference.rs
├── evidence_acquisition.rs
├── evidence_transfer.rs
├── transfer_authorisation.rs
├── transfer_receipt.rs
├── evidence_access_record.rs
├── evidence_seal_reference.rs
├── custody_history.rs
├── custody_gap.rs
└── custody_verification.rs
```

Chain of custody shall establish the documented history of evidence acquisition, handling, access, transfer and preservation.

It shall not be confused with Ledger Core's financial hash-chain implementation.

### 75\. Retention and legal holds

```text
src/retention/
├── mod.rs
├── retention_policy.rs
├── retention_requirement_reference.rs
├── retention_classification.rs
├── retention_period.rs
├── retention_start_event.rs
├── retention_expiry.rs
├── archive_reference.rs
├── disposition_request.rs
├── disposition_approval.rs
└── disposition_evidence.rs

src/legal_hold/
├── mod.rs
├── legal_hold_reference.rs
├── hold_authority.rs
├── hold_scope.rs
├── hold_activation.rs
├── hold_enforcement_contract.rs
├── hold_conflict.rs
├── hold_release.rs
└── hold_evidence.rs
```

Retention periods shall be determined by applicable requirements rather than one universal hardcoded number of years.

Legal holds shall prevent unauthorised destruction of applicable evidence.

The architecture must reconcile evidential preservation with lawful privacy, deletion and data minimisation obligations.

### 76\. Disclosure and confidentiality

```text
src/disclosure/
├── mod.rs
├── disclosure_request.rs
├── disclosure_authority.rs
├── disclosure_scope.rs
├── disclosure_recipient.rs
├── disclosure_purpose.rs
├── disclosure_restriction.rs
├── redaction_contract.rs
├── privileged_evidence_reference.rs
├── disclosure_approval.rs
├── disclosure_manifest.rs
└── disclosure_history.rs
```

An audit engagement does not automatically grant unrestricted authority to disclose private financial information.

Every export and disclosure shall respect its applicable permissions and legal basis.

### 77\. Provenance and explainability

```text
src/provenance/
├── mod.rs
├── source_reference.rs
├── source_revision.rs
├── collection_provenance.rs
├── transformation_provenance.rs
├── calculation_provenance.rs
├── methodology_reference.rs
├── evidence_manifest.rs
└── provenance_verification.rs

src/explainability/
├── mod.rs
├── procedure_explanation.rs
├── sampling_explanation.rs
├── finding_explanation.rs
├── materiality_explanation.rs
├── compliance_explanation.rs
├── conclusion_explanation.rs
├── opinion_explanation.rs
├── uncertainty_explanation.rs
└── limitation_explanation.rs
```

Every significant audit conclusion shall be explainable through its criteria, procedures, evidence and documented professional judgement.

### 78\. Accounting integration

```text
src/accounting_integration/
├── mod.rs
├── accounting_dataset_contract.rs
├── accounting_policy_reference.rs
├── accounting_framework_reference.rs
├── account_reference.rs
├── balance_reference.rs
├── trial_balance_reference.rs
├── financial_statement_reference.rs
├── consolidation_reference.rs
├── accounting_estimate_reference.rs
├── accounting_adjustment_reference.rs
├── proposed_adjustment_request.rs
├── restatement_reference.rs
└── accounting_evidence.rs
```

Accounting shall remain authoritative for recognition, classification, accounting policies, financial statement preparation and accounting adjustments.

Audit shall assess these outputs and their supporting evidence.

### 79\. Ledger Core integration

```text
src/ledger_integration/
├── mod.rs
├── ledger_read_contract.rs
├── ledger_snapshot_reference.rs
├── journal_reference.rs
├── posting_reference.rs
├── transaction_reference.rs
├── reversal_reference.rs
├── ledger_watermark.rs
├── ledger_integrity_result.rs
├── hash_chain_verification_reference.rs
├── balance_reconciliation.rs
├── ledger_evidence_manifest.rs
└── ledger_verification_request.rs
```

### 79.1 Strict responsibility separation

| Capability                          | Authoritative owner                  |
| ----------------------------------- | ------------------------------------ |
| Journal posting                     | Ledger infrastructure                |
| Double-entry validation             | Ledger Core                          |
| Financial transaction atomicity     | Ledger and Storage                   |
| Financial hash-chain implementation | Ledger Core                          |
| Financial reversal validation       | Ledger Core                          |
| Ledger integrity algorithms         | Ledger Core                          |
| Financial balance calculation       | Accounting and ledger infrastructure |
| Audit procedure design              | Audit                                |
| Assessment of ledger evidence       | Audit                                |
| Audit sampling                      | Audit                                |
| Audit working papers                | Audit                                |
| Audit findings                      | Audit                                |
| Independent audit conclusions       | Audit                                |
| Audit report authorisation          | Audit                                |

Audit shall be able to request authoritative ledger verification and preserve the resulting evidence.

It shall not duplicate the implementation of financial transaction integrity.

### 80\. Analytics integration

```text
src/analytics_integration/
├── mod.rs
├── analytical_dataset_reference.rs
├── metric_reference.rs
├── financial_ratio_reference.rs
├── benchmark_reference.rs
├── trend_reference.rs
├── anomaly_reference.rs
├── forecast_reference.rs
├── variance_reference.rs
├── analytical_methodology_reference.rs
├── analytical_reliability_assessment.rs
└── analytical_evidence.rs
```

Analytics shall own general economic and financial analytical interpretation.

Audit shall determine whether an analytical result is suitable evidence for an engagement.

### 81\. Statistics integration

```text
src/statistics_integration/
├── mod.rs
├── statistical_provider.rs
├── probability_reference.rs
├── quantile_reference.rs
├── distribution_reference.rs
├── sample_size_reference.rs
├── random_selection_reference.rs
├── confidence_interval_reference.rs
├── error_projection_reference.rs
├── statistical_uncertainty.rs
└── statistical_evidence.rs
```

Statistics shall own general statistical mathematics.

Audit shall own audit sampling objectives, methodology selection, tolerable error, evidence evaluation and conclusions.

### 82\. Actuarial and valuation integration

```text
src/actuarial_integration/
├── mod.rs
├── actuarial_result_reference.rs
├── actuarial_model_reference.rs
├── assumption_set_reference.rs
├── actuarial_reperformance_request.rs
├── actuarial_uncertainty_reference.rs
└── actuarial_evidence.rs

src/valuation_integration/
├── mod.rs
├── valuation_result_reference.rs
├── valuation_method_reference.rs
├── valuation_input_reference.rs
├── market_data_reference.rs
├── valuation_date_reference.rs
├── valuation_reperformance_request.rs
├── valuation_uncertainty_reference.rs
└── valuation_evidence.rs
```

These integration modules shall consume authoritative calculations and request independent reperformance through approved interfaces.

They shall not reproduce the underlying mathematical engines.

### 83\. Risk and Standards integration

```text
src/risk_integration/
├── mod.rs
├── risk_register_reference.rs
├── risk_assessment_reference.rs
├── risk_exposure_reference.rs
├── control_reference.rs
├── residual_risk_reference.rs
├── risk_acceptance_reference.rs
└── risk_evidence.rs

src/standards_integration/
├── mod.rs
├── standard_reference.rs
├── standard_edition_reference.rs
├── requirement_reference.rs
├── applicability_reference.rs
├── jurisdiction_adoption_reference.rs
├── methodology_mapping.rs
├── conformance_evidence.rs
└── standard_change_assessment.rs
```

Audit shall reference applicable standards and risk information without creating competing registries.

### 84\. Vimbai Intelligence integration

```text
src/intelligence_integration/
├── mod.rs
├── intelligence_finding_reference.rs
├── anomaly_signal.rs
├── control_failure_signal.rs
├── suspicious_pattern_reference.rs
├── evidence_gap_signal.rs
├── recurring_finding_signal.rs
├── investigation_request.rs
├── intelligence_explanation.rs
└── intelligence_evidence.rs
```

Vimbai Intelligence may assist Audit by identifying patterns such as:

| Observed pattern                    | Possible audit response                      |
| ----------------------------------- | -------------------------------------------- |
| Repeated duplicate invoices         | Examine invoice and payment evidence         |
| Unusual manual journal entries      | Perform journal entry testing                |
| Frequent privileged access          | Assess authorisation and access controls     |
| Unexplained inventory discrepancies | Perform inventory reconciliation procedures  |
| Significant valuation changes       | Assess valuation methodology and assumptions |
| Missing supporting documents        | Request additional evidence                  |
| Repeated control failures           | Reassess control reliance                    |
| Unresolved prior findings           | Initiate follow-up procedures                |

Intelligence outputs shall remain distinguishable from verified evidence.

Artificial intelligence shall not be compulsory for Audit to operate.

### 85\. Reporting integration

```text
src/reporting_integration/
├── mod.rs
├── audit_report_contract.rs
├── audit_dashboard_dataset.rs
├── finding_summary_dataset.rs
├── procedure_progress_dataset.rs
├── remediation_dataset.rs
├── compliance_dataset.rs
├── evidence_manifest_contract.rs
├── report_rendering_request.rs
└── report_distribution_request.rs
```

Audit shall supply authoritative audit information.

Reporting shall render and distribute it.

### 86\. Economic event integration

```text
src/economic_events/
├── mod.rs
├── event_reference.rs
├── event_subscription_contract.rs
├── financial_event_mapping.rs
├── operational_event_mapping.rs
├── security_event_mapping.rs
├── correction_event_mapping.rs
├── restatement_event_mapping.rs
├── affected_procedure.rs
├── affected_evidence.rs
└── event_processing_receipt.rs
```

Audit shall consume committed economic and operational events.

It shall not implement another universal event bus, replication engine or general event store.

### 87\. Security integration

```text
src/security_integration/
├── mod.rs
├── security_context.rs
├── audit_resource_descriptor.rs
├── engagement_access.rs
├── evidence_access.rs
├── working_paper_access.rs
├── investigation_access.rs
├── finding_access.rs
├── report_access.rs
├── approval_authority.rs
├── segregation_of_duties.rs
├── delegated_access.rs
├── cross_book_access.rs
├── export_authorisation.rs
├── revocation_reference.rs
└── authorisation_evidence.rs
```

Every audit operation shall integrate with authoritative identity, RBAC, ABAC and zero-trust security decisions.

The Audit crate shall not trust client-supplied identity, role or permission assertions.

An auditor's authority must be established through the appropriate security and engagement contracts.

### 88\. Privacy-preserving audit

```text
src/privacy/
├── mod.rs
├── privacy_context.rs
├── purpose_limitation.rs
├── evidence_minimisation.rs
├── sensitive_evidence.rs
├── personal_information.rs
├── confidential_working_paper.rs
├── restricted_investigation.rs
├── pseudonymisation_reference.rs
├── redaction_reference.rs
├── disclosure_risk.rs
├── privacy_requirement_reference.rs
└── privacy_evidence.rs
```

Audit shall support independent verification without unnecessary disclosure of unrelated private information.

An auditor examining payroll controls may need selected payroll evidence but not unrestricted access to every employee's personal Book.

### 89\. Persistence

```text
src/persistence/
├── mod.rs
├── repository_contract.rs
├── engagement_repository.rs
├── procedure_repository.rs
├── evidence_repository.rs
├── working_paper_repository.rs
├── sample_repository.rs
├── finding_repository.rs
├── remediation_repository.rs
├── trail_repository.rs
├── conclusion_repository.rs
├── report_repository.rs
├── query_contract.rs
├── pagination.rs
├── streaming.rs
└── persistence_error.rs
```

The existing `vimbai_store` integration shall be preserved and reconciled with approved storage interfaces.

Database engines, transaction implementation, physical indexes and general storage management shall remain outside Audit.

### 90\. Execution and concurrency

```text
src/execution/
├── mod.rs
├── execution_request.rs
├── execution_context.rs
├── execution_plan.rs
├── execution_budget.rs
├── execution_priority.rs
├── execution_checkpoint.rs
├── execution_progress.rs
├── execution_cancellation.rs
├── partial_result.rs
└── execution_result.rs

src/concurrency/
├── mod.rs
├── expected_revision.rs
├── engagement_revision_conflict.rs
├── evidence_revision_conflict.rs
├── working_paper_conflict.rs
├── concurrent_finding_update.rs
├── event_sequence_contract.rs
├── atomic_append_contract.rs
├── duplicate_event.rs
├── idempotency_contract.rs
├── snapshot_consistency.rs
└── retry_classification.rs
```

Concurrent auditors shall be able to work on the same engagement without silently overwriting each other's findings or working papers.

Audit event sequencing shall be atomic within the applicable stream.

The current record-count-based sequence allocation must not remain the authoritative mechanism.

### 91\. Offline-first audit

```text
src/offline/
├── mod.rs
├── offline_context.rs
├── offline_capabilities.rs
├── local_engagement_snapshot.rs
├── local_evidence_collection.rs
├── local_working_paper.rs
├── local_sampling.rs
├── local_verification.rs
├── offline_authorisation_reference.rs
├── pending_confirmation.rs
├── pending_review.rs
├── provisional_evidence.rs
├── offline_checkpoint.rs
└── offline_reconciliation.rs
```

Auditors shall be able to perform authorised fieldwork without internet access.

Offline audit capabilities shall include physical observations, document inspection, working papers, sampling, local ledger verification and finding preparation.

Where external confirmation or current authorisation cannot be established offline, the result shall remain appropriately qualified or pending.

### 92\. Synchronisation and federation

```text
src/synchronisation/
├── mod.rs
├── synchronisation_contract.rs
├── engagement_change.rs
├── evidence_change.rs
├── working_paper_change.rs
├── finding_change.rs
├── revision_conflict.rs
├── evidence_conflict.rs
├── sequence_reconciliation.rs
└── synchronisation_evidence.rs

src/federation/
├── mod.rs
├── federated_engagement.rs
├── participating_scope.rs
├── external_auditor_reference.rs
├── federated_evidence_reference.rs
├── verification_package.rs
├── independent_checkpoint_reference.rs
├── cross_organisation_authorisation.rs
├── incomplete_participation.rs
└── federation_evidence.rs
```

Independent organisations shall be able to share authorised audit evidence without surrendering control of their complete financial databases.

Disconnected devices may maintain independently identifiable audit streams. Reconciliation shall preserve original ordering evidence rather than invent a global sequence that did not exist.

Synchronisation transport and distributed replication shall remain with the appropriate infrastructure.

### 93\. Recovery and resilience

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── interrupted_procedure.rs
├── interrupted_evidence_collection.rs
├── interrupted_import.rs
├── interrupted_verification.rs
├── checkpoint_recovery.rs
├── working_paper_recovery.rs
├── evidence_recovery.rs
├── trail_reconciliation.rs
├── integrity_quarantine.rs
├── incomplete_history.rs
└── recovery_report.rs
```

Audit shall recover from power failures, interrupted synchronisation, incomplete evidence imports and failed calculations.

A failed audit workload shall not corrupt authoritative financial records.

Unrecoverable evidence gaps shall be disclosed rather than silently repaired using invented information.

### 94\. Interoperability

```text
src/interoperability/
├── mod.rs
├── import_contract.rs
├── export_contract.rs
├── schema_reference.rs
├── external_audit_reference.rs
├── evidence_mapping.rs
├── procedure_mapping.rs
├── finding_mapping.rs
│
├── imports/
│   ├── mod.rs
│   ├── historical_audit.rs
│   ├── external_working_papers.rs
│   ├── external_evidence.rs
│   ├── external_findings.rs
│   └── external_confirmation.rs
│
└── exports/
    ├── mod.rs
    ├── audit_file.rs
    ├── evidence_package.rs
    ├── verification_package.rs
    ├── finding_register.rs
    ├── compliance_assessment.rs
    ├── audit_report.rs
    └── export_manifest.rs
```

Audit shall support applicable canonical Vimbai exchange formats and approved external audit formats, including SAF-T where relevant.

General document parsing and serialization shall remain with shared infrastructure.

### 95\. International audit standards

Audit shall support versioned methodologies and jurisdiction-specific adoption of applicable standards.

| Framework                       | Application                                  |
| ------------------------------- | -------------------------------------------- |
| ISA 200                         | Overall objectives of an independent auditor |
| ISA 210                         | Engagement terms                             |
| ISA 220                         | Engagement-level quality management          |
| ISA 230                         | Audit documentation                          |
| ISA 240                         | Fraud responsibilities                       |
| ISA 250                         | Laws and regulations                         |
| ISA 260                         | Communication with governance                |
| ISA 265                         | Internal control deficiencies                |
| ISA 300                         | Audit planning                               |
| ISA 315                         | Identification and assessment of risks       |
| ISA 320                         | Materiality                                  |
| ISA 330                         | Responses to assessed risks                  |
| ISA 402                         | Service organisations                        |
| ISA 450                         | Evaluation of misstatements                  |
| ISA 500                         | Audit evidence                               |
| ISA 501                         | Selected evidence considerations             |
| ISA 505                         | External confirmations                       |
| ISA 510                         | Opening balances                             |
| ISA 520                         | Analytical procedures                        |
| ISA 530                         | Audit sampling                               |
| ISA 540                         | Accounting estimates                         |
| ISA 550                         | Related parties                              |
| ISA 560                         | Subsequent events                            |
| ISA 570                         | Going concern                                |
| ISA 580                         | Written representations                      |
| ISA 600                         | Group audits                                 |
| ISA 610                         | Internal auditor work                        |
| ISA 620                         | Auditor's experts                            |
| ISA 700 series                  | Audit reporting and opinions                 |
| ISA 800 series                  | Special-purpose audits                       |
| ISA for LCE                     | Eligible less complex entity audits          |
| ISQM 1 and 2                    | Quality management                           |
| ISAE 3000                       | Other assurance engagements                  |
| ISAE 3402                       | Service organisation controls                |
| ISRE 2400 and 2410              | Review engagements                           |
| ISRS 4400                       | Agreed-upon procedures                       |
| ISSA 5000                       | Sustainability assurance                     |
| IESBA Code                      | Professional ethics and independence         |
| Global Internal Audit Standards | Internal audit                               |
| ISSAI frameworks                | Public-sector audit                          |
| ISO 19011                       | Management system auditing guidance          |
| ISO/IEC 27001                   | Information security management criteria     |
| National auditing standards     | Applicable local requirements                |

Standards shall be identified by edition, effective date, adoption status, jurisdiction and applicable engagement.

The presence of a standard in a registry shall not establish that Vimbai has implemented every requirement of that standard.

### 96\. Reference data structure

```text
data/
├── audit-types/
│   ├── financial/
│   ├── internal/
│   ├── external/
│   ├── forensic/
│   ├── operational/
│   ├── compliance/
│   └── public-sector/
│
├── methodologies/
│   ├── sampling/
│   ├── materiality/
│   ├── risk-assessment/
│   ├── control-testing/
│   ├── substantive-testing/
│   └── assurance/
│
├── procedure-templates/
│   ├── financial-statements/
│   ├── treasury/
│   ├── investment/
│   ├── insurance/
│   ├── pensions/
│   ├── inventory/
│   ├── payroll/
│   └── technology/
│
├── engagement-templates/
├── working-paper-templates/
├── assertion-definitions/
├── evidence-classifications/
├── finding-classifications/
├── severity-methodologies/
├── report-templates/
├── standards-references/
├── jurisdiction-profiles/
├── industry-profiles/
├── reference-calculations/
├── synthetic-evidence/
├── historical-methodologies/
├── provenance/
├── licences/
├── snapshots/
└── manifests/
```

Copyrighted standards shall not be redistributed without the appropriate permissions.

Reference methodologies and templates shall preserve their sources and applicable licensing conditions.

### 97\. Machine-readable schemas

```text
schemas/
├── audit-type.schema.json
├── engagement.schema.json
├── audit-plan.schema.json
├── audit-scope.schema.json
├── audit-criterion.schema.json
├── assertion.schema.json
├── materiality-assessment.schema.json
├── audit-risk-assessment.schema.json
├── control-assessment.schema.json
├── procedure.schema.json
├── population.schema.json
├── sampling-plan.schema.json
├── sample-result.schema.json
├── evidence.schema.json
├── evidence-manifest.schema.json
├── working-paper.schema.json
├── confirmation.schema.json
├── audit-event.schema.json
├── resource-version.schema.json
├── integrity-checkpoint.schema.json
├── lineage.schema.json
├── compliance-assessment.schema.json
├── misstatement.schema.json
├── finding.schema.json
├── remediation.schema.json
├── conclusion.schema.json
├── opinion.schema.json
├── audit-report.schema.json
├── custody-record.schema.json
└── verification-package.schema.json
```

Schemas shall preserve exact monetary information, temporal semantics, canonical identities and evidence provenance.

### 98\. Machine-readable contracts

```text
contracts/
├── crate-contract.toml
├── capabilities.toml
├── dependencies.toml
├── invariants.toml
├── engagement-lifecycle.toml
├── independence.toml
├── materiality.toml
├── sampling.toml
├── evidence.toml
├── working-papers.toml
├── trail-integrity.toml
├── resource-versions.toml
├── lineage.toml
├── compliance.toml
├── findings.toml
├── remediation.toml
├── opinion-authorisation.toml
├── ledger-integration.toml
├── accounting-integration.toml
├── statistics-integration.toml
├── actuarial-integration.toml
├── security.toml
├── privacy.toml
├── retention.toml
├── concurrency.toml
├── persistence.toml
├── synchronisation.toml
├── interoperability.toml
├── compatibility.toml
└── resource-budgets.toml
```

The exact contract formats shall follow approved repository-wide conventions.

### 99\. Architectural dependency model

### Vimbai Audit architecture

Common foundations

Money

Statistics

Actuarial

Valuation

Financial Mathematics

Standards

Calendar

Jurisdiction

Economic Events

Authoritative information

Ledger Core

Accounting

Security

Risk

Analytics

Treasury

Investment

Insurance

Pensions

Assets

Inventory

Taxation

Application orchestration and authorised evidence contracts

Audit domain

Engagements

Planning

Audit sampling

Control assessment

Evidence

Working papers

Independent verification

Compliance

Findings

Remediation

Conclusions

Audit opinions

Reporting

Intelligence

Authorised auditors, organisations and independent verifiers

This diagram represents information flow, not mandatory direct Cargo dependencies.

Cross-domain coordination shall occur through approved contracts and application orchestration.

Circular dependencies and unrestricted domain-to-domain imports shall be prohibited.

### 100\. Fundamental audit invariants

| Invariant              | Requirement                                               |
| ---------------------- | --------------------------------------------------------- |
| Independence           | Required independent reviews cannot be bypassed           |
| Authorisation          | Every operation respects its engagement and Book scope    |
| Evidence integrity     | Evidence alteration is detectable                         |
| Evidence provenance    | Material evidence identifies its source                   |
| Evidence sufficiency   | Missing evidence cannot produce an unsupported conclusion |
| Historical integrity   | Original records and revisions remain distinguishable     |
| Sampling correctness   | Statistical methods produce valid results                 |
| Monetary correctness   | Financial amounts preserve authoritative precision        |
| Completeness           | Truncation and missing populations are disclosed          |
| Traceability           | Findings link to procedures and evidence                  |
| Reproducibility        | Material calculations can be independently reconstructed  |
| Idempotency            | Repeated operations do not duplicate audit effects        |
| Concurrency safety     | Concurrent updates do not silently overwrite records      |
| Confidentiality        | Sensitive evidence remains protected                      |
| Scope isolation        | One organisation cannot access another without authority  |
| Professional authority | Formal opinions require applicable authorisation          |
| Recovery               | Interrupted audit work can be safely resumed              |
| Noninterference        | Audit cannot corrupt authoritative financial records      |

### 101\. Monetary and numerical precision

Audit shall consume Vimbai's authoritative Money representation.

| Information            | Representation                                |
| ---------------------- | --------------------------------------------- |
| Monetary misstatements | Authoritative Money type                      |
| Materiality amounts    | Authoritative Money type                      |
| Currency identity      | Currency foundation                           |
| Confidence levels      | Validated probability or percentage type      |
| Sample sizes           | Validated integer counts                      |
| Statistical estimates  | Approved statistical numerical representation |
| Physical observations  | Units foundation                              |
| Temporal information   | Calendar foundation                           |
| Missing information    | Explicit typed status                         |

The established six-decimal monetary wire boundary shall not be confused with internal calculation precision or currency-specific display precision.

No audit calculation shall silently replace missing monetary information with zero.

### 102\. Universal Book support

| Book type                  | Audit applications                                        |
| -------------------------- | --------------------------------------------------------- |
| Personal                   | Transaction verification, evidence and independent review |
| Household                  | Shared expenses, contributions and accountability         |
| Community                  | Membership contributions, funds and programme expenditure |
| Sole trader                | Revenue, expenditure, tax and inventory examination       |
| Company                    | Financial, internal, external and operational audit       |
| Bank                       | Financial controls and regulatory assurance               |
| Insurance                  | Claims, reserves and underwriting assurance               |
| Pension fund               | Contributions, benefits and actuarial assurance           |
| Government                 | Public expenditure, compliance and performance audit      |
| International organisation | Group, grant and multinational audit                      |
| Nonprofit                  | Restricted funds, donations and programme accountability  |

Audit capabilities shall adapt to the applicable Book type without requiring a separate Audit crate for every Book.

Monetisation shall determine applicable commercial entitlements.

Essential financial integrity evidence and mandatory security records must not disappear because a subscription expires.

### 103\. Scalability and resource management

Audit shall support deployments ranging from resource-constrained mobile devices to national and international audit programmes.

Required capabilities include streaming evidence retrieval, cursor-based pagination, partitioned populations, incremental verification, resumable procedures, bounded memory execution, configurable execution budgets and workload isolation.

A government audit involving billions of transactions must not require every record to be loaded into memory simultaneously.

An individual conducting an offline inventory count must not require a cloud server.

Actual scalability shall be demonstrated through measured workloads rather than assumed from the architecture.

### 104\. Migration of the existing implementation

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── source_inventory.rs
├── legacy_engagement_migration.rs
├── legacy_finding_migration.rs
├── legacy_sample_migration.rs
├── legacy_confidence_migration.rs
├── legacy_event_migration.rs
├── legacy_checksum_migration.rs
├── legacy_sequence_migration.rs
├── legacy_version_migration.rs
├── legacy_lineage_migration.rs
├── legacy_compliance_migration.rs
├── identifier_mapping.rs
├── historical_preservation.rs
├── reconciliation.rs
├── cutover.rs
├── rollback.rs
└── migration_evidence.rs
```

### 104.1 Migration decisions

| Existing implementation          | Required treatment                                                 |
| -------------------------------- | ------------------------------------------------------------------ |
| engagement.rs                    | Expand into engagement lifecycle and associated modules            |
| Embedded findings                | Migrate into independently identifiable records                    |
| Four audit types                 | Preserve as initial registry entries                               |
| Four engagement states           | Map to governed lifecycle states                                   |
| Direct remediation status        | Preserve historical status with appropriate qualification          |
| sampling.rs                      | Replace incorrect mathematics with approved methods                |
| Fixed seed 42                    | Preserve historical draws; use approved new selection policy       |
| Incorrect confidence percentages | Preserve legacy output but correct new authoritative results       |
| Discarded samples                | Persist approved future sampling evidence                          |
| compliance.rs                    | Decompose into trail, integrity, compliance and associated modules |
| Existing event checksums         | Preserve original checksum algorithm and version                   |
| Count-based sequence allocation  | Replace with atomic sequencing contracts                           |
| State-only snapshot checksums    | Introduce comprehensive versioned evidence envelopes               |
| Fixed 500-record retrieval       | Replace with complete paginated retrieval                          |
| Incorrect AUDIT-DESIGN.md        | Replace with reviewed Audit design                                 |

Existing evidence shall not be silently rehashed or rewritten to make historical records appear stronger than they originally were.

Where historical completeness cannot be established, the migration shall preserve that limitation.

### 105\. Compatibility

```text
src/compatibility/
├── mod.rs
├── legacy_engagement_request.rs
├── legacy_engagement_response.rs
├── legacy_sampling_request.rs
├── legacy_sampling_response.rs
├── legacy_event_response.rs
├── legacy_compliance_response.rs
├── schema_compatibility.rs
├── methodology_compatibility.rs
├── version_negotiation.rs
├── compatibility_adapter.rs
├── deprecation.rs
└── compatibility_report.rs
```

Backward compatibility shall not require presenting mathematically incorrect results as authoritative.

Legacy outputs shall be identifiable by their original methodology and version.

### 106\. Validation

```text
src/validation/
├── mod.rs
├── engagement_validation.rs
├── transition_validation.rs
├── independence_validation.rs
├── scope_validation.rs
├── criteria_validation.rs
├── materiality_validation.rs
├── population_validation.rs
├── sampling_validation.rs
├── evidence_validation.rs
├── working_paper_validation.rs
├── event_validation.rs
├── sequence_validation.rs
├── compliance_validation.rs
├── finding_validation.rs
├── remediation_validation.rs
├── conclusion_validation.rs
├── opinion_validation.rs
└── validation_report.rs
```

Invalid inputs, unsupported methodologies and insufficient evidence shall produce explicit errors or qualified results.

### 107\. Diagnostics

```text
src/diagnostics/
├── mod.rs
├── diagnostic.rs
├── diagnostic_code.rs
├── engagement_diagnostic.rs
├── sampling_diagnostic.rs
├── evidence_diagnostic.rs
├── integrity_diagnostic.rs
├── compliance_diagnostic.rs
├── verification_diagnostic.rs
├── execution_profile.rs
├── dependency_status.rs
└── diagnostic_redaction.rs
```

Diagnostics shall help authorised users identify failures without exposing confidential evidence or credentials.

### 108\. Testing architecture

```text
tests/
├── unit/
│   ├── engagements.rs
│   ├── lifecycle.rs
│   ├── materiality.rs
│   ├── sampling.rs
│   ├── evidence.rs
│   ├── findings.rs
│   ├── compliance.rs
│   └── opinions.rs
│
├── conformance/
│   ├── statistical_sampling.rs
│   ├── confidence_levels.rs
│   ├── monetary_precision.rs
│   ├── audit_assertions.rs
│   ├── materiality_semantics.rs
│   ├── evidence_requirements.rs
│   └── opinion_requirements.rs
│
├── property/
│   ├── sample_size_bounds.rs
│   ├── reproducible_selection.rs
│   ├── population_completeness.rs
│   ├── sequence_uniqueness.rs
│   ├── evidence_integrity.rs
│   ├── finding_count_reconciliation.rs
│   └── idempotency.rs
│
├── integrity/
│   ├── modified_event.rs
│   ├── deleted_event.rs
│   ├── inserted_event.rs
│   ├── reordered_event.rs
│   ├── replaced_history.rs
│   ├── invalid_checkpoint.rs
│   └── cross_scope_substitution.rs
│
├── integration/
│   ├── accounting.rs
│   ├── ledger.rs
│   ├── statistics.rs
│   ├── actuarial.rs
│   ├── valuation.rs
│   ├── analytics.rs
│   ├── risk.rs
│   ├── security.rs
│   ├── intelligence.rs
│   └── reporting.rs
│
├── security/
│   ├── cross_book_access.rs
│   ├── actor_impersonation.rs
│   ├── unauthorised_evidence_access.rs
│   ├── unauthorised_opinion_issuance.rs
│   ├── segregation_of_duties.rs
│   ├── confidential_working_papers.rs
│   └── resource_exhaustion.rs
│
├── concurrency/
│   ├── concurrent_event_append.rs
│   ├── concurrent_finding_update.rs
│   ├── concurrent_working_paper_review.rs
│   ├── duplicate_event_delivery.rs
│   └── consistent_snapshot.rs
│
├── offline/
│   ├── offline_engagement.rs
│   ├── offline_sampling.rs
│   ├── offline_evidence.rs
│   ├── offline_verification.rs
│   └── synchronisation_reconciliation.rs
│
├── recovery/
│   ├── interrupted_collection.rs
│   ├── interrupted_verification.rs
│   ├── interrupted_migration.rs
│   ├── checkpoint_recovery.rs
│   └── evidence_recovery.rs
│
├── migration/
│   ├── legacy_engagement.rs
│   ├── legacy_finding.rs
│   ├── legacy_sampling.rs
│   ├── legacy_confidence.rs
│   ├── legacy_event.rs
│   ├── legacy_checksum.rs
│   └── legacy_compliance.rs
│
├── end_to_end/
│   ├── financial_statement_audit.rs
│   ├── internal_audit.rs
│   ├── forensic_engagement.rs
│   ├── government_audit.rs
│   ├── inventory_audit.rs
│   ├── insurance_audit.rs
│   ├── pension_audit.rs
│   ├── continuous_audit.rs
│   └── independent_verification.rs
│
└── fixtures/
    ├── synthetic_populations/
    ├── statistical_reference_results/
    ├── audit_engagements/
    ├── evidence_packages/
    ├── historical_trails/
    ├── integrity_checkpoints/
    └── migration/
```

Cross-domain integration tests shall reside at the appropriate workspace or application layer where direct dependencies would violate architectural boundaries.

### 109\. Performance benchmarks

```text
benches/
├── engagement_query.rs
├── evidence_retrieval.rs
├── population_streaming.rs
├── sample_selection.rs
├── stratified_sampling.rs
├── event_append.rs
├── trail_verification.rs
├── checkpoint_verification.rs
├── lineage_traversal.rs
├── finding_query.rs
├── continuous_procedure.rs
├── evidence_package_export.rs
├── independent_verification.rs
└── large_population_audit.rs
```

Performance testing shall establish actual throughput, memory consumption, recovery behaviour and latency across supported deployment profiles.

### 110\. Documentation structure

```text
docs/
├── ARCHITECTURE.md
├── DOMAIN-BOUNDARIES.md
├── DEPENDENCIES.md
├── DATA-MODEL.md
├── INVARIANTS.md
├── AUDIT-REGISTRY.md
├── GOVERNANCE.md
├── INDEPENDENCE.md
├── ENGAGEMENT-LIFECYCLE.md
├── AUDIT-PLANNING.md
├── ASSERTIONS.md
├── MATERIALITY.md
├── AUDIT-RISK.md
├── CONTROL-ASSESSMENT.md
├── AUDIT-PROCEDURES.md
├── SAMPLING-MATHEMATICS.md
├── POPULATION-INTEGRITY.md
├── EVIDENCE-MODEL.md
├── WORKING-PAPERS.md
├── AUDIT-TRAIL.md
├── RESOURCE-VERSIONS.md
├── LINEAGE.md
├── INTEGRITY-MODEL.md
├── INDEPENDENT-VERIFICATION.md
├── COMPLIANCE-ASSESSMENT.md
├── FORENSIC-AUDIT.md
├── ACTUARIAL-ASSURANCE.md
├── MISSTATEMENTS.md
├── FINDINGS.md
├── REMEDIATION.md
├── AUDIT-CONCLUSIONS.md
├── AUDIT-OPINIONS.md
├── QUALITY-MANAGEMENT.md
├── CONTINUOUS-AUDIT.md
├── CHAIN-OF-CUSTODY.md
├── RETENTION.md
├── ACCOUNTING-INTEGRATION.md
├── LEDGER-INTEGRATION.md
├── ANALYTICS-INTEGRATION.md
├── STATISTICS-INTEGRATION.md
├── SECURITY-MODEL.md
├── PRIVACY-MODEL.md
├── CONCURRENCY-MODEL.md
├── OFFLINE-MODEL.md
├── FEDERATION-MODEL.md
├── RECOVERY-MODEL.md
├── INTEROPERABILITY.md
├── MIGRATION.md
├── PERFORMANCE.md
├── TESTING.md
├── VERIFICATION.md
└── FREEZE-CRITERIA.md
```

Every source file shall have an individual implementation contract specifying its purpose, ownership, responsibilities, prohibited responsibilities, dependencies, inputs, outputs, algorithms, invariants, security, privacy, precision, concurrency, errors, recovery, compatibility, tests and freeze criteria.

This crate-level document establishes the target architecture but does not replace those individual file contracts.

### 111\. Implementation sequence

| Phase | Implementation scope                                    |
| ----- | ------------------------------------------------------- |
| 1     | Complete existing source, consumer and dependency audit |
| 2     | Correct misplaced Audit design document                 |
| 3     | Reconcile audit and Ledger Core responsibilities        |
| 4     | Establish foundation and canonical identities           |
| 5     | Implement audit context and registry                    |
| 6     | Governance, ethics and independence                     |
| 7     | Governed engagement lifecycle                           |
| 8     | Planning, scope, objectives and criteria                |
| 9     | Assertions and materiality                              |
| 10    | Audit risk and control assessment                       |
| 11    | Audit procedures                                        |
| 12    | Correct sampling mathematics                            |
| 13    | Population integrity and reproducible selection         |
| 14    | Substantive and analytical procedures                   |
| 15    | Evidence management                                     |
| 16    | External confirmations                                  |
| 17    | Working papers and documentation                        |
| 18    | Audit trail and atomic sequencing                       |
| 19    | Resource versions and lineage                           |
| 20    | Integrity checkpoints and independent verification      |
| 21    | Compliance and regulatory assessment                    |
| 22    | Financial, internal and external audit                  |
| 23    | Forensic and fraud examination                          |
| 24    | Operational, technology and security audit              |
| 25    | Public-sector and procurement audit                     |
| 26    | Taxation, payroll and inventory audit                   |
| 27    | Assets, liabilities, investment and treasury audit      |
| 28    | Insurance, pensions and actuarial assurance             |
| 29    | Environmental and sustainability assurance              |
| 30    | Grant, project, contract and group audit                |
| 31    | Related parties, going concern and estimates            |
| 32    | Misstatements and findings                              |
| 33    | Recommendations, remediation and follow-up              |
| 34    | Conclusions, opinions and reporting                     |
| 35    | Review and quality management                           |
| 36    | Continuous audit and monitoring                         |
| 37    | Investigations and chain of custody                     |
| 38    | Retention and legal holds                               |
| 39    | Cross-domain integrations                               |
| 40    | Security and privacy                                    |
| 41    | Persistence, execution and concurrency                  |
| 42    | Offline, synchronisation and federation                 |
| 43    | Recovery and interoperability                           |
| 44    | Migration and compatibility                             |
| 45    | Conformance and end-to-end verification                 |
| 46    | Performance validation and production readiness         |

Every implementation phase shall deliver tested functionality rather than empty modules, fabricated evidence or placeholder audit conclusions.

### 112\. Prohibited duplication

| Responsibility                  | Authoritative owner                  |
| ------------------------------- | ------------------------------------ |
| Financial ledger                | Ledger infrastructure                |
| Double-entry validation         | Ledger Core                          |
| Financial hash chains           | Ledger Core                          |
| Financial reversals             | Ledger Core                          |
| Financial recognition           | Accounting                           |
| Financial statements            | Accounting                           |
| Monetary arithmetic             | Common Money                         |
| Currency definitions            | Currency                             |
| Measurement units               | Units                                |
| General statistics              | Statistics                           |
| Probability distributions       | Statistics                           |
| Actuarial calculations          | Actuarial                            |
| Discounting and interest        | Financial Mathematics                |
| Financial valuation             | Valuation                            |
| Financial instruments           | Financial Instruments                |
| Contract definitions            | Contracts                            |
| General risk management         | Risk                                 |
| Financial performance analytics | Analytics                            |
| Asset administration            | Assets                               |
| Liability administration        | Liabilities                          |
| Portfolio administration        | Investment                           |
| Treasury operations             | Treasury                             |
| Insurance administration        | Insurance                            |
| Pension administration          | Pensions                             |
| Environmental administration    | Environmental                        |
| Tax calculation                 | Taxation                             |
| Payroll administration          | Payroll                              |
| Inventory movements             | Inventory                            |
| General document rendering      | Reporting                            |
| OCR and multimodal processing   | Applicable multimodal infrastructure |
| General reasoning               | Intelligence                         |
| Identity administration         | Identity                             |
| Authentication                  | Authentication infrastructure        |
| RBAC and ABAC                   | Authorisation infrastructure         |
| Zero-trust enforcement          | Security                             |
| Cryptographic primitives        | Cryptographic infrastructure         |
| Database engines                | Storage                              |
| General event infrastructure    | Applicable event infrastructure      |
| Replication and transport       | Synchronisation                      |
| Audit engagements               | Audit                                |
| Audit sampling application      | Audit                                |
| Audit evidence assessment       | Audit                                |
| Audit working papers            | Audit                                |
| Audit findings                  | Audit                                |
| Independent audit conclusions   | Audit                                |
| Audit opinion workflow          | Audit                                |

### 113\. D4 design readiness criteria

### Audit D4 review checklist

0/20

Complete inspection of existing Audit source files

Complete audit of consumers and dependency graph

Reconcile Ledger Core integrity responsibilities

Approve audit event and evidence integrity architecture

Approve engagement lifecycle contracts

Approve independence and segregation-of-duties model

Validate statistical sampling methodologies

Approve materiality and audit risk contracts

Approve evidence and working paper contracts

Approve continuous audit architecture

Approve actuarial and valuation integration

Approve compliance and standards mapping

Complete privacy and security threat models

Specify atomic sequencing and concurrency guarantees

Approve historical migration contracts

Specify every individual source file contract

Establish independent verification fixtures

Establish performance and resource budgets

Verify applicable AGENTS.md and architecture requirements

Resolve outstanding architectural decisions

Design review checklist, not independent certification of D4 readiness.

### 114\. Repository verification status

| Assessment                                         | Status                                 |
| -------------------------------------------------- | -------------------------------------- |
| Actual repository accessed                         | Verified                               |
| Commit pinned                                      | Verified                               |
| Existing Audit directory                           | Verified                               |
| Existing Cargo manifest                            | Fully inspected                        |
| Existing lib.rs                                    | Fully inspected                        |
| Existing engagement.rs                             | Substantially inspected                |
| Existing sampling.rs                               | Substantially inspected                |
| Existing compliance.rs                             | Partially inspected                    |
| Existing AUDIT-DESIGN.md                           | Opening content inspected              |
| Incorrect Analytics content in Audit design        | Confirmed                              |
| Sampling mathematical weaknesses                   | Confirmed                              |
| Fixed retrieval limits                             | Confirmed                              |
| Audit trail sequencing weakness                    | Confirmed                              |
| Existing tests                                     | Selected tests inspected, not executed |
| Complete Ledger Core reconciliation at this commit | Outstanding                            |
| Complete workspace consumer audit                  | Outstanding                            |
| Full governance document inspection                | Outstanding                            |
| Individual source file contracts                   | Outstanding                            |
| D4 readiness                                       | Not yet established                    |
| Rust implementation changes                        | None                                   |
| Repository modifications                           | None                                   |

The Repository Manager rejected one bulk source-reading request because of its output budget. Smaller requests succeeded, but the complete source and dependency audit remains outstanding.

The proposed directory decomposition, migration approach and additional audit capabilities are architectural decisions made in this design, not verified existing implementations.

### 115\. Final architectural decision

Retain and comprehensively expand:

```text
rust/crates/domains/audit/
```

Preserve the existing Cargo package:

```text
vimbai_service_audit
```

The crate shall become Vimbai's authoritative audit and assurance domain.

Its relationship with the other components shall remain clear:

Ledger Core protects the integrity of financial recording.

Accounting determines financial recognition, classification and reporting.

Security enforces access and operational security controls.

Risk assesses and manages economic and organisational risk.

Statistics supplies general statistical mathematics.

Actuarial supplies specialised actuarial mathematics.

Valuation supplies economic measurement models.

Analytics interprets economic and financial performance.

Audit independently assesses records, controls, evidence, compliance and conclusions.

Intelligence connects findings and assists reasoning across domains.

Reporting presents and distributes authorised information.

The most important immediate priorities are correcting the existing audit sampling mathematics, eliminating incomplete record retrieval, strengthening audit trail integrity, preserving evidence, implementing governed engagement lifecycles and replacing the incorrectly placed `AUDIT-DESIGN.md`.

Vimbai Audit should ultimately allow an authorised independent auditor to examine financial information from its original source through its final reporting and independently establish what happened, who authorised it, what evidence supports it, which controls applied and whether the resulting information can be relied upon.

All of this shall be achieved without introducing another Ledger Core or duplicating the responsibilities of other Vimbai crates.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 093 implementation handoff reconciliation.** Record before/after immutable revisions and hold invalid state without rewriting committed history. See [operation contracts](../../../../review/BATCH-093-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-093-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 092 implementation handoff reconciliation.** Preserve original terms, independent payment evidence, disputed states and correction lineage. See [operation contracts](../../../../review/BATCH-092-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-092-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 090 implementation handoff reconciliation.** Retain signed lineage across original sale, issue, custody, credit, cost recovery and refund application. See [operation contracts](../../../../review/BATCH-090-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-090-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 083 implementation handoff reconciliation.** Preserve original meter epochs and work identities through migration and correction. See [operation contracts](../../../../review/BATCH-083-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-083-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 082 implementation handoff reconciliation.** Keep archival terms and receipt evidence without exposing another member’s private records. See [operation contracts](../../../../review/BATCH-082-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-082-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 081 implementation handoff reconciliation.** Preserve legacy source bytes and release lineage; metadata repair cannot create a journal. See [operation contracts](../../../../review/BATCH-081-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-081-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 080 implementation handoff reconciliation.** Retain immutable lineage and do not disclose surrounding commercial evidence unnecessarily. See [operation contracts](../../../../review/BATCH-080-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-080-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 079 implementation handoff reconciliation.** Audit evidence records decisions with minimal authorized sensitive detail. See [operation contracts](../../../../review/BATCH-079-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-079-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 077 implementation handoff reconciliation.** Keep immutable release decisions, policy, source/artifact/run metadata and per-owner recovery outcomes with access minimization. See [operation contracts](../../../../review/BATCH-077-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-077-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 076 implementation handoff reconciliation.** Record minimal protected approval, omission and lifecycle evidence; no restricted names, hashes or identifiers in ordinary logs. See [operation contracts](../../../../review/BATCH-076-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-076-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 074 implementation handoff reconciliation.** Keep immutable source terms, approval, allocation and amendment lineage; preserve older statements and explicit unknown outcomes. See [operation contracts](../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 073 implementation handoff reconciliation.** Preserve history of source facts, allowances and issue editions, with scoped reconsideration of corrections and minimized private data. See [operation contracts](../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 072 implementation handoff reconciliation.** Retain original bytes and correction lineage with scoped reviewer evidence; old and revised reports stay independently reproducible. See [operation contracts](../../../../review/BATCH-072-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-072-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 070 implementation handoff reconciliation.** Preserve both account ownership cuts and evidence revisions; noncustodial classification and later correction cannot overwrite original bank entries. See [operation contracts](../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 068 implementation handoff reconciliation.** Preserve scheduled, effective, captured, draft and issued times independently with exact per-slot template lineage. See [operation contracts](../../../../review/BATCH-068-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-068-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 067 implementation handoff reconciliation.** Capture versioned scope, funding terms, evidence, original values and corrective links without changing pre-existing source cut. See [operation contracts](../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 066 implementation handoff reconciliation.** Keep original partner source receipts, reconciliation exception, prior cut, overlay lineage and every authorized change. See [operation contracts](../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 065 implementation handoff reconciliation.** Retain exact old and new cuts for term, qualification and correction decisions while minimizing unnecessary donor exposure. See [operation contracts](../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 063 implementation handoff reconciliation.** Preserve source and destination lineage, exact failures, reviewer decisions, admitted cut and reversal history. See [operation contracts](../../../../review/BATCH-063-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-063-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 061 implementation handoff reconciliation.** A restatement successor preserves original and amendment cuts, reviewer evidence and scoped comparison; withdrawal does not purge history. See [operation contracts](../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 060 implementation handoff reconciliation.** Audit attributable terms, grants, expiry and migrations without payment secrets; historic decisions retain exact original plan and owner evidence. See [operation contracts](../../../../review/BATCH-060-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-060-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 059 implementation handoff reconciliation.** Preserve legacy labels and explicitly record evidence provenance for operative disposition and accountable posting. See [operation contracts](../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 058 implementation handoff reconciliation.** Use immutable scoped revisions and actor evidence, without unnecessary employee data or inferred posting, settlement or remittance. See [operation contracts](../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns engagement scope, evidence review and opinion independence.

# Does not own

This file does not own execution in neighboring domains, external certification or publication authorization.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:127` (`pub fn list_engagements(`): The engagement owner provides an explicit scoped engagement collection function separate from finding and report operations.

Revision 54 source observation at 2187ba166dcc (blob 9a9f5e0d9ff041f353af474871ba311a2481435c): The master separates audit opinions and findings from source-domain ownership.

Proposed protected behavior: Qualified issuance requires a sealed basis, independent reviewer attestation and immutable edition receipt; no compatibility status may stand in for these.

Revision 27 source observation at 2187ba166dcc (blob 9a9f5e0d9ff041f353af474871ba311a2481435c): The pin separates engagement, compliance and sampling modules; local completion flags and checksum results do not establish assurance.
Proposed protected behavior: Freeze engagement scope, objective and planned procedure population before evidence intake. Qualify authenticity, completeness, authorization and review separately. No opinion is generated just because an engagement is Completed; release requires independent sign-off on exact edition and authorized recipients.

Reconciliation rule: Keep engagement list provenance and count separate from a qualified audit population and distinguish open, complete and independently reviewed status at the owner boundary.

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

Persist engagement ID, revision, tested population cut, evidence refs, qualified exceptions and separately signed publication scope.

# Testing

File-specific proposed acceptance (NotRun): List two synthetic engagements with one report-shaped response but no completed-review evidence; preserve two identities and only independently qualified completion.

Proposed acceptance IDs ASX04, ASX05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs AU01, AU02, AU03, AU04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
## Revision 27: qualified evidence cut and findings workflow

1. Freeze a scoped engagement and procedure version. For each source acquire the
   expected capture interval, ordinal bounds, coverage counts and independently
   authenticated evidence checkpoint. Authorize the permitted audit purpose
   and hold only the values needed for it.
2. Verify source authenticity and completeness as independent facts. Read
   stable pages at the same cut; detect repeats, gaps, scope mismatches, and
   missing or invalid checkpoint evidence. A compatible checksum over the
   observed rows is not a complete-cut certificate. Stop on exhaustion with
   a resumable cursor and the cut identity, never with a qualified verdict.
3. Freeze the sample population and method before drawing. Execute the named
   procedure against selected identities, record exceptions individually and
   preserve NotRun/Blocked results. Deficiency and failed test linkage has an
   immutable idempotency key. Resolve partially recorded history with the
   original scoped test identity and never fabricate coverage.
4. Compare the finding revision when changing workflow state. Separately
   record action evidence, independent retest and closure sign-off. Report
   limitations where evidence cannot qualify. A signed opinion identifies
   exactly which engagement and version, tested population, unresolved
   exceptions and reviewer decision it covers.
5. Generate immutable edition bytes and verify them against the approved
   projection. Recheck disclosure and consent scope at release, not just at
   review. Keep sensitive artifacts under scoped access and approved
   retention; immutable history does not require retaining raw personal data
   indefinitely. Confirm relevant data-owner outcomes separately on privacy
   requests and never infer full erasure from a local status.


## Revision 54 implementation contract: qualified audit evidence and issue

This is the proposed protected path. Preserve legacy endpoint names, defaults and outcome labels on the compatibility path. Prefix checksum verification does not establish that the expected final event is present; a legacy completed engagement is not an issued opinion.

### Types and authority

EvidenceRef carries tenant, Book, source-owner class, opaque source ID, source revision, observed cut, effective period, canonical content digest and admissibility. Keep source bytes at the owner. EngagementBasis binds engagement and plan revisions, policy revision, ordered assertions, procedure receipts and a manifest of both supporting and contradictory evidence. An IssueRequest carries scoped identity, expected revision, basis and approved conclusion digests and a stable operation ID. An IssueReceipt binds request digest, edition ID, immutable content digest, predecessor if any and durable commit receipt. Independently store signer generation and version all digest/schema rules. Audit owns assertions, evidence review and opinions, not remediation, access, accounting or financial posting.

### Protocol and refusal

1. Authorize purpose and scope before probing an evidence source. Pin the stable source cuts and collect ordered pages within a configured budget. Require the source's expected terminal proof; a missing page, mixed cut, duplicate audit-unit ID or absent end proof prevents a complete seal. Seal before drawing samples. Persist method version, seed provenance, source manifest digest and ordered selected IDs.
2. Freeze the basis, preserving contradictory evidence and known limitations. Independent approval covers the basis and exact conclusion digests, assignment, policy generation and expiry. Approval does not confer release permission. New evidence, version conflict, reviewer conflict or revocation forces a new basis or review; it does not rewrite previous editions.
3. Commit immutable edition, issue receipt and any authorized outbox intent atomically after rechecking authorization, independence and expected revision at the write fence. Similar-looking requests are not interchangeable. An identical retry returns the same receipt; changed payload with the same scope/key refuses. A lost acknowledgment is unknown until authoritative lookup under the same operation ID. Cancellation before commit drops staging; after commit cancellation cannot erase the edition. Distribution independently authorizes recipient, purpose and edition digest; publication alone does not mean delivery.
4. Finding, remediation claim and qualified independent retest each carry a separate revision. A failed control test and its deficiency must commit atomically, or atomically store the test and a durable pending obligation whose later discharge uses one stable ID. Pending is not complete. A posted correction enters review only through the original scoped ledger receipt.
5. Migrate with the original owner still active until the target maps exact historical IDs, issued editions, basis revisions and evidence edges. Equal counts do not clear an unmapped basis; leave the affected scope on the source. Revalidate grants and hold generation on recovery or before destructive disposition. Restore or export is not authorization to write or disclose.

Use Safe Rust, bounded reads and checked counters; return a resumable checkpoint bound to scope and source cut when a budget is exhausted. Hold no mutation lock across remote reads or delivery. The ASX fixtures are **NotRun** until executed on the exact build and backend; verify scope, coverage, immutable issuance and delivery as separate observations.

## Rev150: Audit file-level implementation readiness

The pinned Audit map contains 1,738 Rust paths. This overlay covers the remaining 1,734 with colocated design contracts and preserves the four existing Rust modules. [Acceptance and migration](AUDIT-ACCEPTANCE-150.md) separates legacy observations from qualified assurance and documents the three overlapping module roots. No source or workflow was changed; proposed acceptance remains NotRun.
