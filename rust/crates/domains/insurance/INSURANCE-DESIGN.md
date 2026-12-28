**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — Universal Insurance Infrastructure

### INSURANCE-DESIGN.md

| Property                | Specification                                           |
| ----------------------- | ------------------------------------------------------- |
| Proposed crate          | rust/crates/domains/insurance/                          |
| Proposed package        | vimbai_insurance                                        |
| Architecture layer      | Business domain                                         |
| Implementation language | Safe Rust                                               |
| Target design readiness | D4                                                      |
| Deployment              | Offline-first, self-hosted, cloud and federated         |
| Financial authority     | Accounting and Ledger Core                              |
| Mathematical foundation | Actuarial, Statistics and applicable calculation crates |

### 1\. Executive purpose

The Insurance domain shall become Vimbai's universal infrastructure for managing insurance products, policies, coverage, underwriting, premiums, claims, benefits, reinsurance and the complete insurance contract lifecycle.

It shall support both organisations providing insurance and individuals or organisations purchasing insurance.

The crate shall accommodate everything from an individual recording a single insurance policy on an offline mobile device to multinational insurers managing millions of policies across multiple jurisdictions.

Its scope shall include:

* Life and non-life insurance.

* Health and medical insurance.

* Property and casualty insurance.

* Agricultural and livestock insurance.

* Motor and transportation insurance.

* Commercial and industrial insurance.

* Microinsurance and community insurance.

* Mutual insurance and cooperative insurance.

* Takaful and other cooperative risk-sharing arrangements.

* Government and social insurance programmes.

* Reinsurance and retrocession.

* Parametric and index-based insurance.

* Insurance underwriting and policy administration.

* Claims administration and settlement coordination.

* Insurance contract grouping and accounting integration.

* Continuous insurance reporting.

* Actuarial-informed insurance operations.

* Fraud risk, security and regulatory integration.

Insurance shall own insurance business operations without duplicating Actuarial mathematics, Risk management, Contracts, Accounting, Liabilities, Treasury, Investment or Ledger Core.

### 2\. Actual repository verification

I accessed the Vimbai repository using the Mukandara Repository Manager and completed an enumeration of the `rust/crates/` directory.

| Property                                 | Verified result                          |
| ---------------------------------------- | ---------------------------------------- |
| Repository                               | Benwellonedge28/Vimbai                   |
| Inspected commit                         | 4d9e0881aff465c978e6ee15c0791edccf85ef07 |
| Complete crate enumeration               | Successful                               |
| Dedicated domains/insurance/ crate       | Not present                              |
| Existing insurance claims implementation | Present                                  |
| Actuarial design                         | Present                                  |
| Contracts design                         | Present                                  |
| Liabilities design                       | Present                                  |
| Risk design                              | Present                                  |

[View the inspected repository snapshot](https://github.com/Benwellonedge28/Vimbai/tree/4d9e0881aff465c978e6ee15c0791edccf85ef07/rust/crates)

### 2.1 Verified relevant repository structure

```text
rust/crates/
├── common/
│   ├── actuarial/
│   │   └── ACTUARIAL-DESIGN.md
│   └── contracts/
│       └── CONTRACTS-DESIGN.md
│
├── calculations/
│   ├── equity_payroll/
│   │   └── src/
│   │       └── pension.rs
│   └── group_accounting/
│       └── src/
│           └── pension.rs
│
├── domains/
│   ├── finance/
│   │   └── src/
│   │       └── insurance_claims.rs
│   ├── liabilities/
│   │   └── LIABILITIES-DESIGN.md
│   └── risk/
│       └── RISK-DESIGN.md
│
└── platform/
    └── identity/
        └── src/
            └── claims.rs
```

The Identity crate's `claims.rs` must not be confused with insurance claims merely because it has the same filename.

The existing `finance/src/insurance_claims.rs` is an important migration candidate. The new Insurance domain should expand and consolidate existing insurance functionality rather than introduce an unrelated parallel implementation.

### 2.2 Existing insurance implementation

I read the complete `domains/finance/src/insurance_claims.rs` source file, including its existing tests, and the Finance crate's `lib.rs`.

The current implementation provides three principal operations:

```rust
file_claim(...)
claims(...)
process_claim(...)
```

It already supports:

* Book-scoped insurance claim records.

* Insurance company identifiers.

* Policy numbers.

* Claim types.

* Incident and claim dates.

* Claim amounts.

* Deductibles.

* Coverage limits.

* Supporting documents.

* Claim processing.

* Approved and denied statuses.

* Settlement amount calculations.

* Exact monetary arithmetic using `vimbai_common::Money`.

The existing settlement calculation is effectively:

S=\\max(0,\\min(C,L)-D)

Where:

* is the calculated settlement.

* is the claim amount.

* is the coverage limit, when applicable.

* is the deductible.

The current implementation treats a zero coverage limit as uncapped.

### 2.3 Verified implementation weaknesses

| Existing behaviour                                         | Required improvement                                 |
| ---------------------------------------------------------- | ---------------------------------------------------- |
| Caller supplies policy number                              | Resolve an authoritative policy and policy version   |
| Caller supplies coverage limit                             | Obtain coverage from applicable policy terms         |
| Caller supplies deductible                                 | Resolve contractual deductible rules                 |
| Missing coverage limit defaults to zero                    | Distinguish unknown, unlimited and zero coverage     |
| Claim type is a string                                     | Extensible, validated classification                 |
| Dates can default to empty strings                         | Validated temporal information                       |
| Claims listing has a fixed limit of 500                    | Cursor-based pagination                              |
| Filtering occurs after retrieving records                  | Scoped, indexed queries                              |
| Processing automatically approves positive covered amounts | Separate assessment, adjudication and approval       |
| Zero covered amount automatically results in denial        | Explicit decision reasons and contractual evaluation |
| Settlement is rounded to two decimal places                | Currency-aware monetary rounding                     |
| Coverage ratio is converted to f64                         | Precision-aware ratio representation                 |
| Processing persists only the resulting status              | Persist complete decision, calculation and evidence  |
| Claim processing reads and updates records separately      | Verified atomicity and concurrency preconditions     |
| No payment confirmation in the inspected function          | Separate approval from actual settlement             |
| Supporting documents are stored as serialized JSON         | Authoritative document references and provenance     |

The existing implementation contains useful regression tests for large monetary amounts, coverage caps, deductibles and company scoping.

These tests must be preserved and expanded.

The new Insurance domain shall retain the useful existing functionality while replacing the simplified claims-processing assumptions with authoritative insurance policy administration.

### 3\. Architectural separation

Conceptual collaboration architecture, not direct domain-to-domain Rust dependencies.

### 3.1 Authoritative responsibilities

| Component             | Authoritative responsibility                                                                      |
| --------------------- | ------------------------------------------------------------------------------------------------- |
| Insurance             | Insurance products, policies, underwriting, coverage, premiums, claims and reinsurance operations |
| Actuarial             | Insurance, mortality, longevity, survival and claims mathematics                                  |
| Statistics            | Probability, distributions, inference and simulation                                              |
| Contracts             | Canonical contractual terms, rights and obligations                                               |
| Economic Events       | Canonical economic event representation                                                           |
| Financial Instruments | Applicable financial instrument definitions                                                       |
| Risk                  | Enterprise risk assessment, appetite, exposure and treatment                                      |
| Liabilities           | Financial obligation lifecycle and liability measurements                                         |
| Assets                | Asset lifecycle and asset-specific measurements                                                   |
| Valuation             | Reusable economic valuation methods                                                               |
| Investment            | Investment portfolios and investment operations                                                   |
| Treasury              | Cash, funding, liquidity and settlement coordination                                              |
| Receivables           | Authoritative receivable administration                                                           |
| Payables              | Authoritative payable administration                                                              |
| Accounting            | Financial recognition, measurement and presentation                                               |
| Ledger Core           | Authoritative financial postings and balances                                                     |
| Security              | Authorisation, protection and enforcement                                                         |
| Compliance            | Regulatory obligations and compliance evaluation                                                  |
| Identity              | Authoritative identities                                                                          |
| Ownership             | Legal and beneficial ownership                                                                    |
| Intelligence          | Cross-domain reasoning and insights                                                               |
| Database              | Persistence and transactional guarantees                                                          |
| Synchronisation       | Replication and distributed coordination                                                          |

Insurance shall not maintain a parallel financial ledger, receivables register, payable register, actuarial engine or enterprise risk register.

### 4\. Comprehensive expanded directory structure

The following is the proposed target architecture, expanding the verified existing insurance claims implementation.

```text
rust/crates/domains/insurance/
├── Cargo.toml
├── README.md
├── INSURANCE-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   │
│   ├── foundation/
│   │   ├── mod.rs
│   │   ├── identifiers.rs
│   │   ├── insurance_scope.rs
│   │   ├── insurance_context.rs
│   │   ├── insurance_role.rs
│   │   ├── insurance_reference.rs
│   │   ├── insurance_state.rs
│   │   ├── invariants.rs
│   │   └── errors.rs
│   │
│   ├── taxonomy/
│   │   ├── mod.rs
│   │   ├── insurance_class.rs
│   │   ├── insurance_subclass.rs
│   │   ├── product_category.rs
│   │   ├── coverage_category.rs
│   │   ├── peril_category.rs
│   │   ├── claim_category.rs
│   │   ├── benefit_category.rs
│   │   └── custom_classification.rs
│   │
│   ├── parties/
│   │   ├── mod.rs
│   │   ├── insurer_reference.rs
│   │   ├── policyholder_reference.rs
│   │   ├── insured_party_reference.rs
│   │   ├── beneficiary_reference.rs
│   │   ├── claimant_reference.rs
│   │   ├── intermediary_reference.rs
│   │   ├── reinsurer_reference.rs
│   │   ├── service_provider_reference.rs
│   │   ├── loss_adjuster_reference.rs
│   │   └── party_relationship.rs
│   │
│   ├── products/
│   │   ├── mod.rs
│   │   ├── product_definition.rs
│   │   ├── product_catalogue.rs
│   │   ├── product_version.rs
│   │   ├── product_configuration.rs
│   │   ├── product_eligibility.rs
│   │   ├── product_availability.rs
│   │   ├── product_approval.rs
│   │   ├── product_publication.rs
│   │   ├── product_withdrawal.rs
│   │   └── product_history.rs
│   │
│   ├── policy/
│   │   ├── mod.rs
│   │   ├── policy_register.rs
│   │   ├── policy_record.rs
│   │   ├── policy_number.rs
│   │   ├── policy_version.rs
│   │   ├── policy_contract_reference.rs
│   │   ├── policy_schedule.rs
│   │   ├── policy_period.rs
│   │   ├── policy_status.rs
│   │   ├── policy_document_reference.rs
│   │   │
│   │   ├── issuance/
│   │   │   ├── mod.rs
│   │   │   ├── application.rs
│   │   │   ├── application_validation.rs
│   │   │   ├── proposal.rs
│   │   │   ├── acceptance.rs
│   │   │   ├── binding.rs
│   │   │   ├── issuance.rs
│   │   │   └── certificate.rs
│   │   │
│   │   ├── amendments/
│   │   │   ├── mod.rs
│   │   │   ├── endorsement.rs
│   │   │   ├── coverage_change.rs
│   │   │   ├── insured_party_change.rs
│   │   │   ├── beneficiary_change.rs
│   │   │   ├── premium_change.rs
│   │   │   └── amendment_history.rs
│   │   │
│   │   ├── renewal/
│   │   │   ├── mod.rs
│   │   │   ├── renewal_eligibility.rs
│   │   │   ├── renewal_offer.rs
│   │   │   ├── renewal_acceptance.rs
│   │   │   ├── automatic_renewal.rs
│   │   │   └── nonrenewal.rs
│   │   │
│   │   └── termination/
│   │       ├── mod.rs
│   │       ├── cancellation.rs
│   │       ├── expiration.rs
│   │       ├── lapse.rs
│   │       ├── reinstatement.rs
│   │       ├── surrender.rs
│   │       ├── rescission.rs
│   │       └── termination_effects.rs
│   │
│   ├── coverage/
│   │   ├── mod.rs
│   │   ├── coverage_definition.rs
│   │   ├── coverage_schedule.rs
│   │   ├── coverage_period.rs
│   │   ├── insured_interest.rs
│   │   ├── insured_subject_reference.rs
│   │   ├── insured_peril.rs
│   │   ├── coverage_trigger.rs
│   │   ├── territorial_scope.rs
│   │   ├── waiting_period.rs
│   │   ├── retroactive_date.rs
│   │   ├── exclusion.rs
│   │   ├── condition.rs
│   │   ├── coverage_eligibility.rs
│   │   ├── coverage_evaluation.rs
│   │   │
│   │   ├── limits/
│   │   │   ├── mod.rs
│   │   │   ├── sum_insured.rs
│   │   │   ├── per_occurrence_limit.rs
│   │   │   ├── aggregate_limit.rs
│   │   │   ├── sublimit.rs
│   │   │   ├── lifetime_limit.rs
│   │   │   ├── limit_utilization.rs
│   │   │   ├── limit_reservation.rs
│   │   │   └── limit_reinstatement.rs
│   │   │
│   │   └── cost_sharing/
│   │       ├── mod.rs
│   │       ├── deductible.rs
│   │       ├── excess.rs
│   │       ├── copayment.rs
│   │       ├── coinsurance.rs
│   │       ├── franchise.rs
│   │       ├── retention.rs
│   │       └── cost_sharing_evaluation.rs
│   │
│   ├── underwriting/
│   │   ├── mod.rs
│   │   ├── underwriting_request.rs
│   │   ├── underwriting_case.rs
│   │   ├── underwriting_profile.rs
│   │   ├── underwriting_evidence.rs
│   │   ├── eligibility_assessment.rs
│   │   ├── insurability_assessment.rs
│   │   ├── exposure_assessment.rs
│   │   ├── risk_result_reference.rs
│   │   ├── actuarial_result_reference.rs
│   │   ├── underwriting_rule.rs
│   │   ├── underwriting_authority.rs
│   │   ├── underwriting_decision.rs
│   │   ├── conditional_acceptance.rs
│   │   ├── referral.rs
│   │   ├── underwriting_override.rs
│   │   ├── underwriting_review.rs
│   │   └── underwriting_history.rs
│   │
│   ├── pricing/
│   │   ├── mod.rs
│   │   ├── pricing_request.rs
│   │   ├── pricing_profile.rs
│   │   ├── actuarial_price_reference.rs
│   │   ├── rating_factor.rs
│   │   ├── rating_table_reference.rs
│   │   ├── exposure_basis.rs
│   │   ├── expense_loading.rs
│   │   ├── commission_loading.rs
│   │   ├── contingency_loading.rs
│   │   ├── profit_loading.rs
│   │   ├── discount.rs
│   │   ├── surcharge.rs
│   │   ├── experience_rating.rs
│   │   ├── no_claim_discount.rs
│   │   ├── pricing_result.rs
│   │   ├── pricing_approval.rs
│   │   └── pricing_version.rs
│   │
│   ├── quotations/
│   │   ├── mod.rs
│   │   ├── quotation_request.rs
│   │   ├── quotation_record.rs
│   │   ├── quotation_options.rs
│   │   ├── quotation_validity.rs
│   │   ├── quotation_revision.rs
│   │   ├── quotation_acceptance.rs
│   │   └── quotation_expiration.rs
│   │
│   ├── premiums/
│   │   ├── mod.rs
│   │   ├── premium_obligation.rs
│   │   ├── premium_schedule.rs
│   │   ├── premium_frequency.rs
│   │   ├── premium_adjustment.rs
│   │   ├── premium_installment.rs
│   │   ├── premium_collection_reference.rs
│   │   ├── premium_receivable_reference.rs
│   │   ├── premium_allocation_reference.rs
│   │   ├── premium_arrears.rs
│   │   ├── premium_grace_period.rs
│   │   ├── premium_waiver.rs
│   │   ├── premium_refund.rs
│   │   ├── return_premium.rs
│   │   ├── premium_audit.rs
│   │   └── premium_reconciliation.rs
│   │
│   ├── claims/
│   │   ├── mod.rs
│   │   ├── claim_register.rs
│   │   ├── claim_record.rs
│   │   ├── claim_number.rs
│   │   ├── claim_status.rs
│   │   ├── claim_relationship.rs
│   │   ├── claim_history.rs
│   │   │
│   │   ├── notification/
│   │   │   ├── mod.rs
│   │   │   ├── first_notice_of_loss.rs
│   │   │   ├── incident_reference.rs
│   │   │   ├── incident_date.rs
│   │   │   ├── reporting_date.rs
│   │   │   ├── notification_validation.rs
│   │   │   └── duplicate_notification.rs
│   │   │
│   │   ├── intake/
│   │   │   ├── mod.rs
│   │   │   ├── claim_submission.rs
│   │   │   ├── claimant_validation.rs
│   │   │   ├── policy_resolution.rs
│   │   │   ├── evidence_requirements.rs
│   │   │   ├── claim_document_reference.rs
│   │   │   └── intake_validation.rs
│   │   │
│   │   ├── investigation/
│   │   │   ├── mod.rs
│   │   │   ├── investigation_case.rs
│   │   │   ├── investigator_assignment.rs
│   │   │   ├── loss_adjuster_report.rs
│   │   │   ├── incident_verification.rs
│   │   │   ├── evidence_verification.rs
│   │   │   ├── fraud_risk_reference.rs
│   │   │   └── investigation_findings.rs
│   │   │
│   │   ├── assessment/
│   │   │   ├── mod.rs
│   │   │   ├── claim_assessment.rs
│   │   │   ├── loss_estimate.rs
│   │   │   ├── damage_assessment.rs
│   │   │   ├── valuation_reference.rs
│   │   │   ├── coverage_assessment.rs
│   │   │   ├── exclusion_assessment.rs
│   │   │   ├── deductible_application.rs
│   │   │   ├── limit_application.rs
│   │   │   ├── underinsurance_assessment.rs
│   │   │   ├── overinsurance_assessment.rs
│   │   │   ├── contribution_assessment.rs
│   │   │   └── assessment_result.rs
│   │   │
│   │   ├── adjudication/
│   │   │   ├── mod.rs
│   │   │   ├── adjudication_request.rs
│   │   │   ├── decision_basis.rs
│   │   │   ├── decision_reason.rs
│   │   │   ├── approval.rs
│   │   │   ├── partial_approval.rs
│   │   │   ├── denial.rs
│   │   │   ├── deferral.rs
│   │   │   ├── referral.rs
│   │   │   ├── decision_authority.rs
│   │   │   └── adjudication_result.rs
│   │   │
│   │   ├── settlement/
│   │   │   ├── mod.rs
│   │   │   ├── settlement_calculation.rs
│   │   │   ├── settlement_offer.rs
│   │   │   ├── settlement_acceptance.rs
│   │   │   ├── settlement_instruction.rs
│   │   │   ├── settlement_obligation_reference.rs
│   │   │   ├── payment_reference.rs
│   │   │   ├── partial_settlement.rs
│   │   │   ├── interim_payment.rs
│   │   │   ├── final_settlement.rs
│   │   │   ├── settlement_reconciliation.rs
│   │   │   └── settlement_confirmation.rs
│   │   │
│   │   ├── appeals/
│   │   │   ├── mod.rs
│   │   │   ├── claim_dispute.rs
│   │   │   ├── appeal_submission.rs
│   │   │   ├── independent_review.rs
│   │   │   ├── revised_decision.rs
│   │   │   └── appeal_resolution.rs
│   │   │
│   │   └── closure/
│   │       ├── mod.rs
│   │       ├── claim_closure.rs
│   │       ├── claim_withdrawal.rs
│   │       ├── claim_reopening.rs
│   │       └── closure_validation.rs
│   │
│   ├── benefits/
│   │   ├── mod.rs
│   │   ├── benefit_definition.rs
│   │   ├── benefit_entitlement.rs
│   │   ├── benefit_trigger.rs
│   │   ├── benefit_schedule.rs
│   │   ├── beneficiary_allocation.rs
│   │   ├── lump_sum_benefit.rs
│   │   ├── periodic_benefit.rs
│   │   ├── indemnity_benefit.rs
│   │   ├── fixed_benefit.rs
│   │   ├── maturity_benefit.rs
│   │   ├── survival_benefit.rs
│   │   ├── death_benefit.rs
│   │   ├── disability_benefit.rs
│   │   └── benefit_payment_reference.rs
│   │
│   ├── recoveries/
│   │   ├── mod.rs
│   │   ├── recovery_case.rs
│   │   ├── subrogation.rs
│   │   ├── salvage.rs
│   │   ├── contribution.rs
│   │   ├── third_party_recovery.rs
│   │   ├── recovery_entitlement.rs
│   │   ├── recovery_receivable_reference.rs
│   │   ├── recovery_payment_reference.rs
│   │   └── recovery_reconciliation.rs
│   │
│   ├── life/
│   │   ├── mod.rs
│   │   ├── term_life.rs
│   │   ├── whole_life.rs
│   │   ├── universal_life.rs
│   │   ├── endowment.rs
│   │   ├── funeral_insurance.rs
│   │   ├── annuity_contract.rs
│   │   ├── investment_linked_policy.rs
│   │   ├── cash_value_reference.rs
│   │   ├── surrender_value_reference.rs
│   │   ├── policy_loan_reference.rs
│   │   ├── participating_policy.rs
│   │   ├── policyholder_bonus.rs
│   │   └── life_policy_lifecycle.rs
│   │
│   ├── health/
│   │   ├── mod.rs
│   │   ├── health_policy.rs
│   │   ├── medical_coverage.rs
│   │   ├── provider_network.rs
│   │   ├── provider_reference.rs
│   │   ├── preauthorization.rs
│   │   ├── treatment_eligibility.rs
│   │   ├── medical_claim.rs
│   │   ├── procedure_reference.rs
│   │   ├── reimbursement.rs
│   │   ├── direct_billing.rs
│   │   ├── coordination_of_benefits.rs
│   │   ├── critical_illness.rs
│   │   └── health_benefit_limits.rs
│   │
│   ├── disability/
│   │   ├── mod.rs
│   │   ├── disability_policy.rs
│   │   ├── income_protection.rs
│   │   ├── disability_definition.rs
│   │   ├── benefit_waiting_period.rs
│   │   ├── eligibility_evidence.rs
│   │   ├── benefit_duration.rs
│   │   └── continuing_eligibility.rs
│   │
│   ├── property/
│   │   ├── mod.rs
│   │   ├── property_policy.rs
│   │   ├── building_coverage.rs
│   │   ├── contents_coverage.rs
│   │   ├── fire_coverage.rs
│   │   ├── theft_coverage.rs
│   │   ├── natural_peril_coverage.rs
│   │   ├── replacement_cost_reference.rs
│   │   ├── actual_cash_value_reference.rs
│   │   └── property_claim.rs
│   │
│   ├── casualty/
│   │   ├── mod.rs
│   │   ├── general_liability.rs
│   │   ├── professional_indemnity.rs
│   │   ├── employer_liability.rs
│   │   ├── product_liability.rs
│   │   ├── public_liability.rs
│   │   ├── directors_officers.rs
│   │   ├── legal_expense.rs
│   │   └── casualty_claim.rs
│   │
│   ├── motor/
│   │   ├── mod.rs
│   │   ├── vehicle_reference.rs
│   │   ├── motor_policy.rs
│   │   ├── third_party_coverage.rs
│   │   ├── comprehensive_coverage.rs
│   │   ├── collision_coverage.rs
│   │   ├── fleet_insurance.rs
│   │   ├── repair_assessment.rs
│   │   ├── total_loss_assessment.rs
│   │   └── motor_claim.rs
│   │
│   ├── transport/
│   │   ├── mod.rs
│   │   ├── marine_insurance.rs
│   │   ├── aviation_insurance.rs
│   │   ├── cargo_insurance.rs
│   │   ├── transit_insurance.rs
│   │   ├── travel_insurance.rs
│   │   └── transport_claim.rs
│   │
│   ├── agriculture/
│   │   ├── mod.rs
│   │   ├── crop_insurance.rs
│   │   ├── livestock_insurance.rs
│   │   ├── forestry_insurance.rs
│   │   ├── aquaculture_insurance.rs
│   │   ├── yield_coverage.rs
│   │   ├── weather_coverage.rs
│   │   ├── agricultural_exposure.rs
│   │   └── agricultural_claim.rs
│   │
│   ├── commercial/
│   │   ├── mod.rs
│   │   ├── business_interruption.rs
│   │   ├── machinery_breakdown.rs
│   │   ├── construction_insurance.rs
│   │   ├── engineering_insurance.rs
│   │   ├── cyber_insurance.rs
│   │   ├── fidelity_insurance.rs
│   │   ├── political_risk_insurance.rs
│   │   └── commercial_package.rs
│   │
│   ├── credit_insurance/
│   │   ├── mod.rs
│   │   ├── trade_credit_insurance.rs
│   │   ├── export_credit_insurance.rs
│   │   ├── mortgage_insurance.rs
│   │   ├── credit_life_insurance.rs
│   │   ├── insured_credit_reference.rs
│   │   ├── default_trigger.rs
│   │   └── credit_insurance_claim.rs
│   │
│   ├── surety/
│   │   ├── mod.rs
│   │   ├── surety_contract_reference.rs
│   │   ├── performance_bond.rs
│   │   ├── payment_bond.rs
│   │   ├── bid_bond.rs
│   │   ├── guarantee_call.rs
│   │   └── surety_recovery.rs
│   │
│   ├── parametric/
│   │   ├── mod.rs
│   │   ├── index_definition.rs
│   │   ├── observation_source_reference.rs
│   │   ├── trigger_threshold.rs
│   │   ├── trigger_verification.rs
│   │   ├── payout_schedule.rs
│   │   ├── basis_risk_reference.rs
│   │   ├── observation_dispute.rs
│   │   └── parametric_benefit.rs
│   │
│   ├── group_insurance/
│   │   ├── mod.rs
│   │   ├── master_policy.rs
│   │   ├── group_reference.rs
│   │   ├── member_enrollment.rs
│   │   ├── member_eligibility.rs
│   │   ├── dependent_coverage.rs
│   │   ├── membership_change.rs
│   │   ├── group_premium_allocation.rs
│   │   ├── member_certificate.rs
│   │   └── group_claim.rs
│   │
│   ├── microinsurance/
│   │   ├── mod.rs
│   │   ├── microinsurance_profile.rs
│   │   ├── simplified_enrollment.rs
│   │   ├── flexible_premium_schedule.rs
│   │   ├── simplified_claim_intake.rs
│   │   ├── community_distribution.rs
│   │   └── microinsurance_coverage.rs
│   │
│   ├── mutual/
│   │   ├── mod.rs
│   │   ├── mutual_scheme.rs
│   │   ├── member_reference.rs
│   │   ├── member_contribution.rs
│   │   ├── mutual_coverage.rs
│   │   ├── surplus_distribution_reference.rs
│   │   ├── member_assessment.rs
│   │   └── mutual_scheme_governance.rs
│   │
│   ├── takaful/
│   │   ├── mod.rs
│   │   ├── takaful_scheme.rs
│   │   ├── participant_reference.rs
│   │   ├── participant_risk_fund_reference.rs
│   │   ├── participant_contribution.rs
│   │   ├── tabarru_allocation.rs
│   │   ├── wakala_fee.rs
│   │   ├── mudaraba_allocation.rs
│   │   ├── surplus_distribution.rs
│   │   ├── qard_reference.rs
│   │   └── retakaful_reference.rs
│   │
│   ├── social_insurance/
│   │   ├── mod.rs
│   │   ├── scheme_reference.rs
│   │   ├── enrollment.rs
│   │   ├── contribution_reference.rs
│   │   ├── contribution_eligibility.rs
│   │   ├── unemployment_benefit.rs
│   │   ├── sickness_benefit.rs
│   │   ├── maternity_benefit.rs
│   │   ├── employment_injury_benefit.rs
│   │   ├── survivor_benefit.rs
│   │   └── social_insurance_entitlement.rs
│   │
│   ├── reinsurance/
│   │   ├── mod.rs
│   │   ├── reinsurance_register.rs
│   │   ├── reinsurer_reference.rs
│   │   ├── treaty_reference.rs
│   │   ├── treaty_period.rs
│   │   ├── facultative_placement.rs
│   │   ├── automatic_cession.rs
│   │   ├── ceded_exposure.rs
│   │   ├── assumed_exposure.rs
│   │   ├── retention.rs
│   │   │
│   │   ├── proportional/
│   │   │   ├── mod.rs
│   │   │   ├── quota_share.rs
│   │   │   ├── surplus_share.rs
│   │   │   ├── premium_allocation.rs
│   │   │   └── claim_allocation.rs
│   │   │
│   │   ├── nonproportional/
│   │   │   ├── mod.rs
│   │   │   ├── excess_of_loss.rs
│   │   │   ├── catastrophe_excess.rs
│   │   │   ├── stop_loss.rs
│   │   │   ├── attachment_point.rs
│   │   │   ├── treaty_layer.rs
│   │   │   ├── aggregate_exhaustion.rs
│   │   │   └── reinstatement.rs
│   │   │
│   │   ├── administration/
│   │   │   ├── mod.rs
│   │   │   ├── cession_record.rs
│   │   │   ├── ceded_premium.rs
│   │   │   ├── reinsurance_commission.rs
│   │   │   ├── profit_commission.rs
│   │   │   ├── bordereau.rs
│   │   │   ├── reinsurance_statement.rs
│   │   │   └── treaty_reconciliation.rs
│   │   │
│   │   ├── recoverables/
│   │   │   ├── mod.rs
│   │   │   ├── recoverable_entitlement.rs
│   │   │   ├── recovery_calculation.rs
│   │   │   ├── recovery_request.rs
│   │   │   ├── recovery_receivable_reference.rs
│   │   │   ├── recovery_confirmation.rs
│   │   │   └── recovery_dispute.rs
│   │   │
│   │   └── retrocession/
│   │       ├── mod.rs
│   │       ├── retrocession_contract_reference.rs
│   │       ├── retroceded_exposure.rs
│   │       ├── retrocession_allocation.rs
│   │       └── retrocession_reconciliation.rs
│   │
│   ├── coinsurance/
│   │   ├── mod.rs
│   │   ├── coinsurance_agreement_reference.rs
│   │   ├── lead_insurer.rs
│   │   ├── participating_insurer.rs
│   │   ├── participation_share.rs
│   │   ├── premium_allocation.rs
│   │   ├── claim_allocation.rs
│   │   └── participation_reconciliation.rs
│   │
│   ├── distribution/
│   │   ├── mod.rs
│   │   ├── distribution_channel.rs
│   │   ├── agent_reference.rs
│   │   ├── broker_reference.rs
│   │   ├── intermediary_agreement_reference.rs
│   │   ├── intermediary_authority.rs
│   │   ├── delegated_underwriting.rs
│   │   ├── delegated_claims_authority.rs
│   │   └── distribution_monitoring.rs
│   │
│   ├── commissions/
│   │   ├── mod.rs
│   │   ├── commission_agreement_reference.rs
│   │   ├── commission_entitlement.rs
│   │   ├── commission_schedule.rs
│   │   ├── initial_commission.rs
│   │   ├── renewal_commission.rs
│   │   ├── commission_adjustment.rs
│   │   ├── commission_clawback.rs
│   │   ├── commission_payable_reference.rs
│   │   └── commission_reconciliation.rs
│   │
│   ├── portfolios/
│   │   ├── mod.rs
│   │   ├── insurance_portfolio.rs
│   │   ├── portfolio_membership.rs
│   │   ├── portfolio_classification.rs
│   │   ├── portfolio_exposure.rs
│   │   ├── portfolio_snapshot.rs
│   │   ├── portfolio_transfer.rs
│   │   ├── run_off_portfolio.rs
│   │   └── portfolio_reconciliation.rs
│   │
│   ├── contract_groups/
│   │   ├── mod.rs
│   │   ├── contract_group.rs
│   │   ├── grouping_profile.rs
│   │   ├── cohort_definition.rs
│   │   ├── cohort_membership.rs
│   │   ├── profitability_classification_reference.rs
│   │   ├── onerous_group_reference.rs
│   │   ├── group_recognition_reference.rs
│   │   └── group_history.rs
│   │
│   ├── actuarial_integration/
│   │   ├── mod.rs
│   │   ├── actuarial_request.rs
│   │   ├── actuarial_model_reference.rs
│   │   ├── actuarial_assumption_reference.rs
│   │   ├── mortality_input.rs
│   │   ├── longevity_input.rs
│   │   ├── morbidity_input.rs
│   │   ├── lapse_input.rs
│   │   ├── claims_experience_input.rs
│   │   ├── expense_experience_input.rs
│   │   ├── cash_flow_projection_reference.rs
│   │   ├── premium_result_reference.rs
│   │   ├── reserve_result_reference.rs
│   │   ├── actuarial_result_validation.rs
│   │   └── actuarial_provenance.rs
│   │
│   ├── reserves/
│   │   ├── mod.rs
│   │   ├── reserve_case.rs
│   │   ├── case_estimate.rs
│   │   ├── outstanding_claim_input.rs
│   │   ├── reported_claim_input.rs
│   │   ├── unreported_claim_estimate_reference.rs
│   │   ├── claim_development_reference.rs
│   │   ├── loss_triangle_input.rs
│   │   ├── premium_reserve_reference.rs
│   │   ├── liability_measurement_reference.rs
│   │   ├── reserve_review.rs
│   │   └── reserve_reconciliation.rs
│   │
│   ├── measurement_integration/
│   │   ├── mod.rs
│   │   ├── measurement_request.rs
│   │   ├── measurement_profile.rs
│   │   ├── contract_boundary_reference.rs
│   │   ├── fulfilment_cash_flow_reference.rs
│   │   ├── discount_rate_reference.rs
│   │   ├── risk_adjustment_reference.rs
│   │   ├── contractual_service_margin_reference.rs
│   │   ├── remaining_coverage_reference.rs
│   │   ├── incurred_claims_reference.rs
│   │   ├── loss_component_reference.rs
│   │   ├── loss_recovery_component_reference.rs
│   │   ├── coverage_units_input.rs
│   │   ├── acquisition_cash_flow_input.rs
│   │   └── measurement_result_reference.rs
│   │
│   ├── risk_integration/
│   │   ├── mod.rs
│   │   ├── underwriting_exposure.rs
│   │   ├── claims_exposure.rs
│   │   ├── catastrophe_exposure.rs
│   │   ├── geographic_concentration_input.rs
│   │   ├── reinsurance_counterparty_input.rs
│   │   ├── risk_appetite_reference.rs
│   │   ├── risk_limit_reference.rs
│   │   ├── stress_scenario_reference.rs
│   │   └── risk_assessment_reference.rs
│   │
│   ├── asset_liability_integration/
│   │   ├── mod.rs
│   │   ├── insurance_cash_flow_input.rs
│   │   ├── liability_duration_reference.rs
│   │   ├── asset_duration_reference.rs
│   │   ├── investment_portfolio_reference.rs
│   │   ├── liquidity_requirement_input.rs
│   │   ├── matching_assessment_reference.rs
│   │   └── funding_requirement_reference.rs
│   │
│   ├── catastrophe/
│   │   ├── mod.rs
│   │   ├── catastrophe_event_reference.rs
│   │   ├── catastrophe_claim_group.rs
│   │   ├── affected_policy_identification.rs
│   │   ├── geographic_exposure_input.rs
│   │   ├── aggregate_loss_reference.rs
│   │   ├── catastrophe_model_reference.rs
│   │   └── catastrophe_response_coordination.rs
│   │
│   ├── fraud_integration/
│   │   ├── mod.rs
│   │   ├── duplicate_claim_signal.rs
│   │   ├── inconsistent_evidence_signal.rs
│   │   ├── suspicious_claim_signal.rs
│   │   ├── fraud_assessment_reference.rs
│   │   ├── investigation_referral.rs
│   │   └── investigation_outcome_reference.rs
│   │
│   ├── customer_service/
│   │   ├── mod.rs
│   │   ├── policy_service_request.rs
│   │   ├── coverage_inquiry.rs
│   │   ├── claim_status_inquiry.rs
│   │   ├── complaint.rs
│   │   ├── complaint_resolution.rs
│   │   ├── service_history.rs
│   │   └── communication_reference.rs
│   │
│   ├── governance/
│   │   ├── mod.rs
│   │   ├── insurance_mandate.rs
│   │   ├── underwriting_authority.rs
│   │   ├── claims_authority.rs
│   │   ├── delegated_authority.rs
│   │   ├── approval_reference.rs
│   │   ├── exception_reference.rs
│   │   └── independent_review.rs
│   │
│   ├── policies/
│   │   ├── mod.rs
│   │   ├── operational_policy.rs
│   │   ├── policy_version.rs
│   │   ├── policy_resolution.rs
│   │   ├── underwriting_policy.rs
│   │   ├── pricing_policy.rs
│   │   ├── claims_policy.rs
│   │   ├── settlement_policy.rs
│   │   ├── reinsurance_policy.rs
│   │   └── exception_policy.rs
│   │
│   ├── compliance_integration/
│   │   ├── mod.rs
│   │   ├── licensing_reference.rs
│   │   ├── product_approval_reference.rs
│   │   ├── disclosure_requirement_reference.rs
│   │   ├── conduct_requirement_reference.rs
│   │   ├── solvency_requirement_reference.rs
│   │   ├── regulatory_reporting_reference.rs
│   │   └── compliance_evidence_reference.rs
│   │
│   ├── taxation_integration/
│   │   ├── mod.rs
│   │   ├── premium_tax_input.rs
│   │   ├── insurance_levy_input.rs
│   │   ├── withholding_tax_input.rs
│   │   ├── tax_exemption_reference.rs
│   │   └── tax_result_reference.rs
│   │
│   ├── reporting/
│   │   ├── mod.rs
│   │   ├── report_request.rs
│   │   ├── report_scope.rs
│   │   ├── policy_register_report.rs
│   │   ├── coverage_report.rs
│   │   ├── premium_report.rs
│   │   ├── claims_report.rs
│   │   ├── settlement_report.rs
│   │   ├── outstanding_claims_report.rs
│   │   ├── claims_development_report.rs
│   │   ├── reinsurance_report.rs
│   │   ├── portfolio_report.rs
│   │   ├── underwriting_report.rs
│   │   ├── profitability_reference_report.rs
│   │   ├── operational_performance_report.rs
│   │   └── historical_report.rs
│   │
│   ├── indicators/
│   │   ├── mod.rs
│   │   ├── claims_frequency_input.rs
│   │   ├── claims_severity_input.rs
│   │   ├── loss_ratio_result.rs
│   │   ├── expense_ratio_result.rs
│   │   ├── combined_ratio_result.rs
│   │   ├── renewal_rate_result.rs
│   │   ├── lapse_rate_result.rs
│   │   ├── retention_rate_result.rs
│   │   ├── claim_processing_duration.rs
│   │   └── indicator_provenance.rs
│   │
│   ├── intelligence/
│   │   ├── mod.rs
│   │   ├── coverage_gap_signal.rs
│   │   ├── underinsurance_signal.rs
│   │   ├── overlapping_coverage_signal.rs
│   │   ├── renewal_signal.rs
│   │   ├── lapse_signal.rs
│   │   ├── claims_deterioration_signal.rs
│   │   ├── premium_arrears_signal.rs
│   │   ├── reserve_deviation_signal.rs
│   │   ├── reinsurance_exhaustion_signal.rs
│   │   └── signal_explanation.rs
│   │
│   ├── disclosures/
│   │   ├── mod.rs
│   │   ├── policyholder_disclosure.rs
│   │   ├── coverage_disclosure.rs
│   │   ├── exclusion_disclosure.rs
│   │   ├── premium_disclosure.rs
│   │   ├── insurance_contract_inputs.rs
│   │   ├── claims_development_inputs.rs
│   │   ├── reinsurance_inputs.rs
│   │   └── disclosure_provenance.rs
│   │
│   ├── financial_effects/
│   │   ├── mod.rs
│   │   ├── financial_effect_candidate.rs
│   │   ├── premium_effect.rs
│   │   ├── claim_effect.rs
│   │   ├── benefit_effect.rs
│   │   ├── commission_effect.rs
│   │   ├── reinsurance_effect.rs
│   │   ├── recovery_effect.rs
│   │   ├── refund_effect.rs
│   │   └── accounting_review_request.rs
│   │
│   ├── events/
│   │   ├── mod.rs
│   │   ├── insurance_event.rs
│   │   ├── policy_issued.rs
│   │   ├── policy_amended.rs
│   │   ├── policy_renewed.rs
│   │   ├── policy_lapsed.rs
│   │   ├── policy_terminated.rs
│   │   ├── premium_due.rs
│   │   ├── premium_received_reference.rs
│   │   ├── claim_filed.rs
│   │   ├── claim_assessed.rs
│   │   ├── claim_approved.rs
│   │   ├── claim_denied.rs
│   │   ├── claim_settled.rs
│   │   ├── claim_reopened.rs
│   │   ├── benefit_triggered.rs
│   │   ├── reinsurance_cession_created.rs
│   │   └── recovery_confirmed.rs
│   │
│   ├── temporal/
│   │   ├── mod.rs
│   │   ├── effective_time.rs
│   │   ├── recorded_time.rs
│   │   ├── occurrence_time.rs
│   │   ├── notification_time.rs
│   │   ├── coverage_as_of.rs
│   │   ├── policy_as_of.rs
│   │   ├── claim_as_of.rs
│   │   └── historical_reconstruction.rs
│   │
│   ├── continuous_processing/
│   │   ├── mod.rs
│   │   ├── incremental_policy_projection.rs
│   │   ├── incremental_premium_projection.rs
│   │   ├── incremental_claim_projection.rs
│   │   ├── incremental_coverage_utilization.rs
│   │   ├── incremental_portfolio_projection.rs
│   │   ├── incremental_reinsurance_projection.rs
│   │   ├── incremental_indicator_projection.rs
│   │   ├── measurement_invalidation.rs
│   │   ├── processing_watermark.rs
│   │   └── projection_recovery.rs
│   │
│   ├── profiles/
│   │   ├── mod.rs
│   │   ├── insurance_profile.rs
│   │   ├── policyholder.rs
│   │   ├── personal.rs
│   │   ├── household.rs
│   │   ├── community.rs
│   │   ├── sole_trader.rs
│   │   ├── commercial.rs
│   │   ├── insurer.rs
│   │   ├── reinsurer.rs
│   │   ├── intermediary.rs
│   │   ├── mutual_insurer.rs
│   │   ├── public_sector.rs
│   │   └── custom_profile.rs
│   │
│   ├── queries/
│   │   ├── mod.rs
│   │   ├── product_query.rs
│   │   ├── policy_query.rs
│   │   ├── coverage_query.rs
│   │   ├── premium_query.rs
│   │   ├── claim_query.rs
│   │   ├── benefit_query.rs
│   │   ├── reinsurance_query.rs
│   │   ├── historical_query.rs
│   │   ├── filters.rs
│   │   └── pagination.rs
│   │
│   ├── evidence/
│   │   ├── mod.rs
│   │   ├── insurance_evidence.rs
│   │   ├── source_reference.rs
│   │   ├── policy_evidence.rs
│   │   ├── underwriting_evidence.rs
│   │   ├── claims_evidence.rs
│   │   ├── actuarial_evidence.rs
│   │   ├── approval_evidence.rs
│   │   ├── settlement_evidence.rs
│   │   ├── document_reference.rs
│   │   └── provenance.rs
│   │
│   ├── reconciliation/
│   │   ├── mod.rs
│   │   ├── policy_reconciliation.rs
│   │   ├── premium_reconciliation.rs
│   │   ├── claim_reconciliation.rs
│   │   ├── coverage_limit_reconciliation.rs
│   │   ├── settlement_reconciliation.rs
│   │   ├── reinsurance_reconciliation.rs
│   │   ├── actuarial_result_reconciliation.rs
│   │   ├── accounting_reference_reconciliation.rs
│   │   ├── ledger_reference_reconciliation.rs
│   │   └── discrepancy_resolution.rs
│   │
│   ├── ports/
│   │   ├── mod.rs
│   │   ├── insurance_repository.rs
│   │   ├── contract_provider.rs
│   │   ├── actuarial_provider.rs
│   │   ├── statistics_provider.rs
│   │   ├── valuation_provider.rs
│   │   ├── identity_provider.rs
│   │   ├── ownership_provider.rs
│   │   ├── asset_provider.rs
│   │   ├── liability_provider.rs
│   │   ├── receivable_provider.rs
│   │   ├── payable_provider.rs
│   │   ├── treasury_provider.rs
│   │   ├── investment_provider.rs
│   │   ├── risk_provider.rs
│   │   ├── accounting_provider.rs
│   │   ├── ledger_observation_provider.rs
│   │   ├── compliance_provider.rs
│   │   ├── tax_provider.rs
│   │   ├── document_provider.rs
│   │   ├── observation_provider.rs
│   │   ├── authorization_context.rs
│   │   └── transaction_context.rs
│   │
│   ├── consistency/
│   │   ├── mod.rs
│   │   ├── operation_identity.rs
│   │   ├── version_preconditions.rs
│   │   ├── policy_consistency.rs
│   │   ├── coverage_consistency.rs
│   │   ├── claim_consistency.rs
│   │   ├── benefit_consistency.rs
│   │   ├── settlement_consistency.rs
│   │   ├── reinsurance_consistency.rs
│   │   ├── idempotency_context.rs
│   │   └── conflict_detection.rs
│   │
│   ├── offline/
│   │   ├── mod.rs
│   │   ├── cached_policy.rs
│   │   ├── cached_coverage.rs
│   │   ├── offline_application.rs
│   │   ├── offline_claim_submission.rs
│   │   ├── offline_evidence_capture.rs
│   │   ├── provisional_assessment.rs
│   │   ├── pending_confirmation.rs
│   │   ├── stale_information.rs
│   │   └── conflict_resolution_rules.rs
│   │
│   ├── migration/
│   │   ├── mod.rs
│   │   ├── legacy_insurance_claim.rs
│   │   ├── legacy_claim_status.rs
│   │   ├── legacy_claim_amount.rs
│   │   ├── legacy_coverage_limit.rs
│   │   ├── legacy_supporting_documents.rs
│   │   ├── legacy_policy_reference.rs
│   │   ├── external_policy_import.rs
│   │   ├── external_claim_import.rs
│   │   ├── external_reinsurance_import.rs
│   │   └── migration_validation.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_requests.rs
│   │   ├── legacy_responses.rs
│   │   ├── legacy_service_exports.rs
│   │   ├── legacy_storage_mapping.rs
│   │   └── deprecation_policy.rs
│   │
│   ├── verification/
│   │   ├── mod.rs
│   │   ├── policy_verification.rs
│   │   ├── coverage_verification.rs
│   │   ├── premium_verification.rs
│   │   ├── claim_verification.rs
│   │   ├── settlement_verification.rs
│   │   ├── reinsurance_verification.rs
│   │   ├── actuarial_result_verification.rs
│   │   ├── historical_verification.rs
│   │   └── reproducibility.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── insurance_diagnostics.rs
│       ├── policy_diagnostics.rs
│       ├── claim_diagnostics.rs
│       ├── data_quality_report.rs
│       ├── consistency_report.rs
│       └── processing_diagnostics.rs
│
├── tests/
│   ├── foundation/
│   ├── products/
│   ├── policy/
│   ├── coverage/
│   ├── underwriting/
│   ├── pricing/
│   ├── quotations/
│   ├── premiums/
│   ├── claims/
│   ├── benefits/
│   ├── recoveries/
│   ├── life/
│   ├── health/
│   ├── disability/
│   ├── property/
│   ├── casualty/
│   ├── motor/
│   ├── transport/
│   ├── agriculture/
│   ├── commercial/
│   ├── credit_insurance/
│   ├── surety/
│   ├── parametric/
│   ├── group_insurance/
│   ├── microinsurance/
│   ├── mutual/
│   ├── takaful/
│   ├── social_insurance/
│   ├── reinsurance/
│   ├── coinsurance/
│   ├── distribution/
│   ├── commissions/
│   ├── portfolios/
│   ├── contract_groups/
│   ├── actuarial_integration/
│   ├── reserves/
│   ├── measurement_integration/
│   ├── risk_integration/
│   ├── catastrophe/
│   ├── accounting_integration/
│   ├── ledger_integration/
│   ├── continuous_processing/
│   ├── temporal/
│   ├── security/
│   ├── concurrency/
│   ├── offline/
│   ├── recovery/
│   ├── migration/
│   ├── property_tests/
│   └── regression/
│
├── benches/
│   ├── policy_issuance.rs
│   ├── coverage_evaluation.rs
│   ├── claim_processing.rs
│   ├── aggregate_limit_utilization.rs
│   ├── premium_schedules.rs
│   ├── reinsurance_allocation.rs
│   ├── portfolio_processing.rs
│   ├── historical_queries.rs
│   └── continuous_reporting.rs
│
└── docs/
    ├── ARCHITECTURE.md
    ├── DOMAIN_BOUNDARIES.md
    ├── INSURANCE_MODEL.md
    ├── INSURANCE_TAXONOMY.md
    ├── PRODUCTS.md
    ├── POLICY_ADMINISTRATION.md
    ├── COVERAGE.md
    ├── UNDERWRITING.md
    ├── PRICING.md
    ├── QUOTATIONS.md
    ├── PREMIUMS.md
    ├── CLAIMS.md
    ├── CLAIM_ADJUDICATION.md
    ├── CLAIM_SETTLEMENT.md
    ├── BENEFITS.md
    ├── RECOVERIES.md
    ├── LIFE_INSURANCE.md
    ├── HEALTH_INSURANCE.md
    ├── DISABILITY_INSURANCE.md
    ├── PROPERTY_INSURANCE.md
    ├── CASUALTY_INSURANCE.md
    ├── MOTOR_INSURANCE.md
    ├── TRANSPORT_INSURANCE.md
    ├── AGRICULTURAL_INSURANCE.md
    ├── COMMERCIAL_INSURANCE.md
    ├── CREDIT_INSURANCE.md
    ├── SURETY.md
    ├── PARAMETRIC_INSURANCE.md
    ├── GROUP_INSURANCE.md
    ├── MICROINSURANCE.md
    ├── MUTUAL_INSURANCE.md
    ├── TAKAFUL.md
    ├── SOCIAL_INSURANCE.md
    ├── REINSURANCE.md
    ├── COINSURANCE.md
    ├── RETROCESSION.md
    ├── DISTRIBUTION.md
    ├── COMMISSIONS.md
    ├── PORTFOLIOS.md
    ├── CONTRACT_GROUPS.md
    ├── ACTUARIAL_INTEGRATION.md
    ├── STATISTICS_INTEGRATION.md
    ├── RESERVE_INTEGRATION.md
    ├── IFRS_17_INTEGRATION.md
    ├── ACCOUNTING_INTEGRATION.md
    ├── LEDGER_INTEGRATION.md
    ├── RISK_INTEGRATION.md
    ├── ASSET_LIABILITY_INTEGRATION.md
    ├── TREASURY_INTEGRATION.md
    ├── INVESTMENT_INTEGRATION.md
    ├── CATASTROPHE_MANAGEMENT.md
    ├── FRAUD_INTEGRATION.md
    ├── CUSTOMER_PROTECTION.md
    ├── GOVERNANCE.md
    ├── REGULATORY_INTEGRATION.md
    ├── MONETARY_PRECISION.md
    ├── CONTINUOUS_PROCESSING.md
    ├── TEMPORAL_SEMANTICS.md
    ├── CONCURRENCY.md
    ├── OFFLINE_OPERATION.md
    ├── SECURITY.md
    ├── PRIVACY.md
    ├── MIGRATION.md
    ├── CONFORMANCE.md
    ├── VERIFICATION.md
    ├── PERFORMANCE_ENGINEERING.md
    ├── IMPLEMENTATION_PLAN.md
    └── READINESS.md
```

All insurance subclasses shall compose the same policy, coverage, premium and claims infrastructure.

Motor insurance, health insurance and life insurance must not each implement separate general-purpose policy registers, claims engines or financial posting systems.

Similarly, repeated filenames across specialised modules shall represent specialised rules or adapters, not duplicated canonical implementations.

### 5\. Universal insurance operating model

Insurance shall support different operational perspectives.

| Perspective    | Responsibilities                                          |
| -------------- | --------------------------------------------------------- |
| Policyholder   | Manage purchased insurance, premiums and submitted claims |
| Insurer        | Underwrite, issue and administer insurance policies       |
| Reinsurer      | Assume and administer reinsured exposure                  |
| Broker         | Coordinate insurance placement and servicing              |
| Agent          | Perform authorised distribution activities                |
| Mutual insurer | Administer member-based risk sharing                      |
| Government     | Administer applicable public insurance programmes         |
| Community      | Administer authorised collective insurance arrangements   |
| Employer       | Coordinate employee insurance coverage                    |
| Beneficiary    | Manage applicable benefit entitlements                    |

The same insurance policy may be represented differently to its insurer, policyholder and beneficiary.

Their Books remain independently authoritative for their own records. Sharing a policy reference must not automatically grant access to another organisation's confidential information.

### 6\. Canonical insurance policy model

Every insurance policy shall have a stable identity and versioned contractual basis.

| Attribute                | Purpose                               |
| ------------------------ | ------------------------------------- |
| Policy ID                | Stable internal identity              |
| Policy number            | External or issuer-defined identifier |
| Product reference        | Applicable insurance product          |
| Product version          | Product terms at issuance             |
| Contract reference       | Authoritative contractual agreement   |
| Insurer reference        | Insurance provider                    |
| Policyholder reference   | Contracting policyholder              |
| Insured party references | Covered persons or entities           |
| Beneficiary references   | Applicable benefit recipients         |
| Insured interest         | Interest protected by the policy      |
| Coverage references      | Applicable coverage components        |
| Premium schedule         | Contractual premium requirements      |
| Effective period         | Applicable coverage duration          |
| Jurisdiction             | Applicable legal context              |
| Policy version           | Historical and concurrency control    |
| Policy status            | Current operational state             |
| Evidence references      | Supporting documents and decisions    |

Policy numbers shall not be assumed globally unique. Their uniqueness scope shall be established by the issuing organisation and applicable product rules.

### 7\. Insurance product configuration

An insurer shall be able to introduce new insurance products without rewriting the entire Insurance crate.

Products shall be composed from reusable capabilities:

| Product component   | Example                             |
| ------------------- | ----------------------------------- |
| Eligibility         | Applicable insured population       |
| Coverage            | Property damage                     |
| Insured peril       | Fire                                |
| Exclusion           | Contractually excluded damage       |
| Premium basis       | Insured value and exposure duration |
| Deductible          | Per-occurrence deductible           |
| Benefit             | Reimbursement of covered loss       |
| Limits              | Annual aggregate limit              |
| Claims requirements | Supporting loss evidence            |
| Renewal             | Annual renewal                      |
| Jurisdiction        | Applicable national requirements    |

Product versions must remain immutable once used for issued policies.

Changes shall create new versions and must not silently change previously issued contracts.

### 8\. Policy lifecycle

Illustrative policy lifecycle. Actual transitions depend on contractual and jurisdictional requirements.

Policy administration shall distinguish:

* Application from an accepted contract.

* Quotation from binding coverage.

* Binding coverage from document issuance.

* Premium arrears from confirmed lapse.

* Cancellation from expiration.

* Surrender from rescission.

* Reinstatement from new issuance.

A policy that has expired may still have valid outstanding claims arising from covered events.

### 9\. Coverage evaluation

Coverage shall be determined using authoritative policy terms applicable to the insured event.

The evaluation must consider insured parties, insured interests, perils, exclusions, geographical restrictions, policy periods, waiting periods, contractual conditions, deductibles and applicable limits.

Coverage triggers shall support occurrence-based, claims-made, claims-made-and-reported, parametric and other validated contractual models.

The current implementation's caller-supplied coverage limit and deductible shall be replaced by authoritative policy resolution.

### 9.1 Coverage limits

| Limit type       | Application                                 |
| ---------------- | ------------------------------------------- |
| Per occurrence   | Maximum coverage for an occurrence          |
| Per claim        | Maximum coverage for an individual claim    |
| Aggregate        | Maximum across defined claims and periods   |
| Sublimit         | Restricted coverage for a specific category |
| Lifetime         | Maximum over an applicable lifetime         |
| Shared limit     | Coverage shared by multiple insured parties |
| Reinstated limit | Contractually restored coverage capacity    |

Unlimited coverage, zero coverage and unknown coverage must be separate states.

### 10\. Claims settlement calculation

The existing calculation shall remain available as a specific contractual settlement method, not the universal method for every insurance product.

### Illustrative insurance settlement calculator

Eligible claim amount ($)

Applicable coverage limit ($)

Deductible ($)

Insurer participation

100%

Eligible claim

$10,000.00

After coverage cap

$8,000.00

Deductible applied

$300.00

Illustrative insurer settlement

### $7,700.00

Assumes the cap applies before the deductible and insurer participation. Actual contractual calculation order may differ.

Production settlement calculations shall support:

* Contract-specific calculation order.

* Deductibles and excesses.

* Coinsurance and copayments.

* Underinsurance provisions.

* Depreciation where contractually applicable.

* Replacement-cost coverage.

* Shared aggregate limits.

* Multiple insurance policies.

* Interim and partial payments.

* Non-monetary benefits.

* Applicable currency rounding.

The browser illustration is not the proposed production numerical implementation.

### 11\. Underwriting

Underwriting determines whether and under what conditions an insurer is prepared to accept an insurance exposure.

Insurance shall own underwriting applications, decisions, referrals, conditions and authority requirements.

Actuarial shall provide applicable quantitative estimates. Risk shall provide relevant exposure and risk assessment results.

| Underwriting outcome   | Meaning                              |
| ---------------------- | ------------------------------------ |
| Accepted               | Applicable requirements satisfied    |
| Conditionally accepted | Additional conditions apply          |
| Referred               | Further authorised review required   |
| Deferred               | Required evidence unavailable        |
| Declined               | Application not accepted             |
| Withdrawn              | Applicant withdrew                   |
| Expired                | Application or offer no longer valid |

Underwriting decisions must be explainable and supported by applicable evidence.

Models must not use prohibited discriminatory factors or unsupported assumptions. Sensitive information must be collected only when legally permitted and necessary.

### 12\. Insurance pricing

Insurance pricing shall combine validated actuarial results with applicable commercial and contractual pricing policies.

An illustrative premium structure is:

### Illustrative annual insurance premium

Expected claims

$600

Administration

$150

Distribution

$100

Risk and contingency loading

$75

Profit loading

$50

Applicable taxes and levies

$25

Total premium

### $1,000

Hypothetical pricing components, not prescribed insurance rates.

Insurance shall own the commercial pricing decision and quotation.

Actuarial shall own the mathematical calculation of expected claims, life-contingent premiums, loss distributions and actuarial assumptions.

Tax shall calculate applicable taxes and levies.

### 13\. Premium administration

Premium administration shall distinguish contractual premiums from accounting revenue and actual cash receipts.

| Concept             | Meaning                                                                       |
| ------------------- | ----------------------------------------------------------------------------- |
| Quoted premium      | Proposed insurance price                                                      |
| Written premium     | Premium associated with written business under the applicable reporting basis |
| Due premium         | Contractually payable amount                                                  |
| Collected premium   | Confirmed receipt                                                             |
| Outstanding premium | Unsettled premium obligation                                                  |
| Earned premium      | Amount determined under an applicable earning basis                           |
| Insurance revenue   | Amount recognised under the applicable accounting framework                   |
| Ceded premium       | Premium attributable to reinsurance                                           |
| Return premium      | Applicable premium refund                                                     |

Under IFRS 17, insurance revenue is not simply the premium received or written.

Insurance shall maintain premium schedules and contractual entitlements. Receivables shall maintain applicable receivable records. Treasury and payment integrations shall provide confirmed receipts. Accounting and Ledger Core shall record financial effects.

### 14\. Claims lifecycle

Claims assessment, approval, payment and closure are separate operations.

The existing three-operation claims service shall be expanded into a complete lifecycle.

A claim shall support multiple claim lines, supporting documents, insured parties, beneficiaries, applicable coverage components, assessments, decisions, payment instructions, confirmed payments, recoveries and appeals.

A claim must not be marked paid merely because it was approved.

### 15\. Claims investigation and adjudication

Claims decisions shall preserve the following evidence:

| Evidence               | Requirement                             |
| ---------------------- | --------------------------------------- |
| Policy version         | Applicable contractual terms            |
| Insured event          | Verified occurrence information         |
| Claimant entitlement   | Authority to submit or receive benefits |
| Coverage evaluation    | Applicable coverage and exclusions      |
| Loss assessment        | Validated loss amount                   |
| Deductible calculation | Contractual basis                       |
| Limit utilisation      | Available coverage                      |
| Decision reason        | Explainable outcome                     |
| Decision authority     | Applicable approval evidence            |
| Settlement calculation | Reproducible monetary result            |

Claims may be approved fully, approved partially, denied, deferred or referred for further review.

A zero immediate settlement does not necessarily establish that a claim is invalid. It may be below a deductible, subject to additional evidence or eligible for a different benefit.

Appeals and revised decisions shall preserve the original decision history.

### 16\. Insurance benefits

Insurance shall support different benefit models without assuming every claim reimburses an actual financial loss.

| Benefit model      | Example                                          |
| ------------------ | ------------------------------------------------ |
| Indemnity          | Reimbursement of covered property damage         |
| Fixed benefit      | Contractually specified critical illness benefit |
| Lump sum           | Death benefit                                    |
| Periodic benefit   | Disability income replacement                    |
| Maturity benefit   | Endowment maturity payment                       |
| Survival benefit   | Benefit contingent on survival                   |
| Service benefit    | Covered medical treatment                        |
| Parametric benefit | Payment triggered by an observed index           |

Benefit calculations involving survival, mortality, morbidity or other life contingencies shall consume Actuarial results.

### 17\. Life insurance

Life insurance shall support term life, whole life, universal life, endowment, funeral insurance, participating policies, investment-linked policies and insured annuity contracts.

Hypothetical life insurance values. Actual values depend on policy terms, charges, guarantees and actuarial assumptions.

Insurance shall administer policy terms, beneficiaries, maturity, surrender, premium waivers and benefit events.

Actuarial shall calculate applicable life-contingent values.

Investment shall administer supporting investment positions.

Liabilities and Accounting shall determine applicable financial obligations and recognition.

### 18\. Health insurance

Health insurance shall support medical policies, provider networks, reimbursement, direct billing, preauthorisation, waiting periods, dependants, copayments and benefit utilisation.

Insurance shall not become a medical records system or clinical diagnosis engine.

Medical evidence shall be referenced through protected interfaces.

Particularly sensitive medical information must be subject to purpose limitation, restricted access and applicable retention requirements.

Health insurance coverage decisions must remain distinct from medical treatment recommendations.

### 19\. Property, casualty and motor insurance

Property insurance shall consume authoritative asset references where available.

| Insurance responsibility   | Assets responsibility                    |
| -------------------------- | ---------------------------------------- |
| Insured property reference | Property register                        |
| Covered perils             | Asset classification                     |
| Sum insured                | Asset measurement                        |
| Claim eligibility          | Asset lifecycle                          |
| Replacement coverage terms | Replacement valuation inputs             |
| Insurance settlement       | Asset impairment or disposal information |

A destroyed asset may generate an insurance claim and an asset impairment or disposal event.

Those are related but distinct economic events. Insurance must not automatically net the insurance proceeds against the asset's carrying amount.

### 20\. Agricultural insurance

Agricultural insurance shall support crop, livestock, forestry, aquaculture, weather and yield-related coverage.

It shall consume relevant evidence such as insured acreage, livestock quantities, verified weather observations, production records and applicable agricultural valuations.

The same infrastructure shall serve a smallholder farmer using Vimbai offline and a multinational agricultural insurer.

### 21\. Parametric insurance

Parametric insurance provides benefits based on a contractually defined observation or trigger rather than necessarily assessing actual individual loss.

### Illustrative drought insurance

Observed rainfall during the insured period

### 160 mm

| Rainfall       | Contractual payout |
| -------------- | ------------------ |
| 300 mm or more | $0                 |
| 200–299 mm     | $250               |
| 100–199 mm     | $500               |
| Below 100 mm   | $1000              |

Illustrative triggered benefit

### $500

Hypothetical contract thresholds, not an actual insurance product.

Production parametric coverage must preserve the observation source, observation period, measurement units, trigger version and verification evidence.

Basis risk shall be assessed through the Risk domain.

### 22\. Commercial and specialty insurance

Commercial insurance shall support business interruption, machinery breakdown, construction, engineering, cyber, fidelity, professional indemnity and other specialised products.

Business interruption calculations may consume Accounting records, historical business performance and validated forecasting results.

Insurance shall evaluate contractual entitlement rather than create another forecasting or accounting engine.

### 23\. Group insurance

Group insurance shall support master policies and member-level coverage.

An employer, community or association may hold a master policy while individual members hold coverage certificates.

Membership shall be effective-dated. A person joining or leaving a group must not silently alter historical coverage.

Cross-border community membership shall support applicable territorial restrictions and jurisdiction-specific requirements.

### 24\. Microinsurance

Microinsurance shall use the same core infrastructure with simplified product and operational profiles.

It shall support small premiums, flexible collection schedules, simplified enrollment, accessible claims submission, low-bandwidth environments and offline evidence capture.

Microinsurance must not mean weaker financial integrity, weaker security or less reliable contractual records.

### 25\. Mutual insurance and Takaful

Insurance shall support member-owned and cooperative insurance arrangements.

For Takaful, the domain shall support participant contributions, risk fund references, applicable operator fees, surplus allocations, retakaful and other contractually relevant arrangements.

Participant funds and operator funds must remain distinguishable.

Ownership, Accounting, Treasury and Ledger Core shall retain their authoritative responsibilities for fund ownership, financial segregation, cash and accounting balances.

Applicable religious, contractual and regulatory requirements shall be supplied through validated product profiles and qualified governance, not assumed to be identical across all arrangements.

### 26\. Social and government insurance

Social insurance shall support applicable public programmes for sickness, unemployment, maternity, employment injury, disability and survivor benefits.

The domain shall consume contribution histories, enrollment information and applicable statutory eligibility requirements.

Government programmes must not be automatically classified as commercial insurance contracts for accounting purposes.

Pension administration shall remain a separate responsibility. Insurance may administer insured annuity and pension-related insurance contracts without absorbing an entire pension administration system.

### 27\. Reinsurance

Reinsurance shall become a first-class insurance business capability.

The original insurer's obligations to its policyholders generally remain distinct from its rights under reinsurance contracts.

Reinsurance shall support facultative placements, treaty arrangements, proportional coverage, non-proportional coverage, assumed business, ceded business and retrocession.

### 27.1 Quota-share reinsurance

### Quota-share reinsurance illustration

Eligible gross claim ($)

Reinsurance participation

40%

Retained claim

$600,000.00

Ceded claim

$400,000.00

Assumes the entire claim qualifies under the quota-share treaty.

### 27.2 Excess-of-loss reinsurance

For a simple single-layer treaty:

R=\\min(\\max(L-A,0),C)

Where is the recoverable, is eligible loss, is the attachment point and is the layer limit.

### Excess-of-loss illustration

Attachment: $200,000 · Layer limit: $500,000

Eligible loss

$800,000

Reinsurance recovery

### $500,000

Retained loss

### $300,000

Production reinsurance shall support multiple layers, aggregate exhaustion, reinstatement premiums, treaty exclusions, event aggregation, contractual allocation order and applicable recovery conditions.

Reinsurance recoverables must not be treated as confirmed cash receipts.

### 28\. Coinsurance

Coinsurance shall support multiple insurers participating in the same insured exposure.

Participation shares must reconcile to the applicable agreement.

The system must distinguish the policyholder's cost-sharing percentage from the participation percentages of multiple insurers.

Each participating insurer shall retain its own financial records.

### 29\. Recoveries, salvage and subrogation

Insurance shall administer contractual and legal recovery rights arising from claims.

| Recovery type        | Purpose                                                       |
| -------------------- | ------------------------------------------------------------- |
| Subrogation          | Pursue applicable recovery rights against responsible parties |
| Salvage              | Recover value from damaged insured property                   |
| Contribution         | Obtain applicable contributions from other insurers           |
| Reinsurance recovery | Recover amounts under reinsurance contracts                   |
| Overpayment recovery | Recover amounts paid incorrectly where permitted              |

Insurance owns the recovery case and entitlement evidence.

Receivables, Assets, Ownership, Accounting and Ledger Core retain their respective authoritative responsibilities.

### 30\. Actuarial integration

I inspected the introduction of the actual `common/actuarial/ACTUARIAL-DESIGN.md`.

It explicitly establishes Actuarial as the common mathematical foundation and excludes insurance administration from its responsibilities.

This boundary shall be maintained.

| Actuarial owns                 | Insurance owns                           |
| ------------------------------ | ---------------------------------------- |
| Mortality models               | Life policy administration               |
| Survival probabilities         | Survival benefit administration          |
| Morbidity models               | Health and disability coverage           |
| Claims frequency mathematics   | Claims experience preparation            |
| Claims severity distributions  | Claims administration                    |
| Actuarial premium calculations | Commercial premium quotations            |
| Loss development mathematics   | Claims development data                  |
| Reserve estimation models      | Operational reserve inputs and reviews   |
| Life-contingent valuations     | Benefit entitlement and policy lifecycle |
| Actuarial projections          | Insurance portfolio administration       |
| Actuarial assumptions          | Application of approved assumptions      |
| Actuarial simulations          | Operational interpretation of results    |

The Insurance crate shall never implement its own mortality table engine, survival mathematics, actuarial reserving engine or general-purpose simulation engine.

### 30.1 Actuarial data feedback

Experience updates shall not automatically modify approved actuarial assumptions or existing insurance contracts.

Model revisions shall follow applicable validation, approval and versioning requirements.

### 31\. Insurance reserves

Insurance shall provide authoritative operational inputs for reserving.

| Reserve-related concept                | Responsible component                              |
| -------------------------------------- | -------------------------------------------------- |
| Individual claim case estimate         | Insurance                                          |
| Reported outstanding claim information | Insurance                                          |
| Claims development observations        | Insurance                                          |
| IBNR estimation                        | Actuarial                                          |
| Claims development models              | Actuarial                                          |
| Discounted liability measurement       | Liabilities and applicable calculation foundations |
| Accounting recognition                 | Accounting                                         |
| Authoritative posted liability balance | Ledger Core                                        |

IBNR means incurred but not reported claims.

Insurance must not create fictitious individual claims to represent aggregate IBNR estimates.

### 31.1 Claims development

### Illustrative cumulative claims development

Amounts in thousands of dollars

| Accident year | 12m | 24m | 36m | 48m |
| ------------- | --- | --- | --- | --- |
| 2023          | 500 | 720 | 810 | 850 |
| 2024          | 560 | 780 | 890 | —   |
| 2025          | 620 | 880 | —   | —   |
| 2026          | 700 | —   | —   | —   |

Insurance supplies validated historical observations. Actuarial performs applicable claims development and reserve estimation.

### 32\. IFRS 17 integration

Insurance shall provide the operational information required for applicable insurance contract accounting.

It shall not independently become an IFRS 17 accounting engine.

Supported integration shall accommodate the General Measurement Model, Premium Allocation Approach where eligible, and Variable Fee Approach where applicable.

| IFRS 17 concept                  | Insurance contribution                                       |
| -------------------------------- | ------------------------------------------------------------ |
| Insurance contract               | Contract and policy references                               |
| Contract boundary                | Contractual information and applicable assessment references |
| Portfolio                        | Operational portfolio membership                             |
| Contract group                   | Group membership and accounting classification references    |
| Annual cohort                    | Applicable contract issuance information                     |
| Fulfilment cash flows            | Premium, benefit, claims and expense inputs                  |
| Risk adjustment                  | Approved measurement result reference                        |
| Contractual service margin       | Accounting measurement reference                             |
| Coverage units                   | Insurance service information                                |
| Liability for remaining coverage | Applicable measurement reference                             |
| Liability for incurred claims    | Applicable measurement reference                             |
| Onerous contracts                | Classification and loss-component references                 |
| Reinsurance held                 | Separate reinsurance contract information                    |
| Acquisition cash flows           | Applicable acquisition expense inputs                        |

### 32.1 Conceptual insurance liability measurement

### Illustrative insurance contract measurement

Cash flows

CSM

Present value of future cash flows

$700,000

Risk adjustment

$100,000

Contractual service margin

$200,000

Illustrative carrying amount

### $1,000,000

Simplified positive-liability illustration under a relevant measurement basis. Not a universal IFRS 17 calculation.

Accounting shall determine recognition, classification, grouping requirements and presentation.

Liabilities and the applicable mathematical foundations shall provide measurement capabilities according to the final reconciled architecture.

Insurance shall provide policy-level operational evidence and maintain references to approved measurement results.

### 33\. Insurance and Risk integration

The recently designed Risk domain explicitly covers underwriting risk, claims risk, premium risk, reserve risk, catastrophe risk and reinsurance risk.

Insurance must not duplicate those assessments.

| Insurance provides     | Risk evaluates            |
| ---------------------- | ------------------------- |
| Active policies        | Underwriting exposure     |
| Claims experience      | Claims deterioration      |
| Premium schedules      | Premium uncertainty       |
| Geographic exposures   | Catastrophe concentration |
| Reinsurance treaties   | Reinsurance exposure      |
| Reinsurer recoverables | Counterparty risk         |
| Reserve inputs         | Reserve uncertainty       |
| Product portfolio      | Concentration risk        |
| Operational records    | Operational risk          |

Risk appetite and limits may influence underwriting decisions, but authoritative insurance policy administration remains within Insurance.

### 34\. Asset-liability management integration

Insurers often hold investment assets to support future policyholder obligations.

Hypothetical asset-liability cash-flow comparison.

Insurance shall provide policyholder cash-flow requirements.

Actuarial shall calculate applicable projections.

Investment shall administer investment portfolios.

Treasury shall manage funding and liquidity.

Risk shall assess mismatches and uncertainty.

Insurance shall not establish another investment portfolio or cash management system.

### 35\. Insurance performance indicators

Insurance shall support operational and financial performance analysis through applicable calculation foundations.

### Illustrative insurance combined ratio

Earned premiums ($)

Incurred claims ($)

Applicable expenses ($)

Loss ratio

### 65.0%

Expense ratio

### 25.0%

Combined ratio

### 90.0%

Illustrative underwriting profit before other effects.

Production indicators shall preserve the applicable denominator, reporting basis, period, currency, gross or net basis, source records and calculation methodology.

Additional indicators shall include claims frequency, claims severity, policy retention, renewal rates, lapse rates, average settlement duration and reinsurance utilisation.

### 36\. Insurance intelligence without AI

Insurance shall provide deterministic and explainable insights.

| Capability                     | Purpose                                            |
| ------------------------------ | -------------------------------------------------- |
| Coverage gap detection         | Identify potentially uninsured exposures           |
| Overlapping coverage detection | Identify potentially duplicated protection         |
| Underinsurance detection       | Compare applicable coverage with exposure evidence |
| Renewal detection              | Identify approaching policy expiry                 |
| Lapse detection                | Identify applicable lapse conditions               |
| Claims deterioration           | Identify worsening claims experience               |
| Duplicate claim signals        | Identify possible duplicate submissions            |
| Reserve deviation signals      | Identify differences from approved estimates       |
| Premium arrears detection      | Identify overdue contractual premiums              |
| Reinsurance exhaustion         | Identify depleted treaty capacity                  |
| Missing evidence detection     | Identify incomplete claim documentation            |

Signals shall explain the source observations and triggering rules.

A fraud signal must never be treated as proof of fraud. A coverage gap signal must not automatically recommend or purchase an insurance product.

Vimbai Intelligence may combine these signals with information from other domains.

### 37\. Continuous insurance processing

Insurance shall operate continuously rather than wait for monthly or annual closing periods.

Users shall be able to view their applicable insurance information at any minute, hour, day or year.

When a premium payment is confirmed, the applicable premium projection shall update.

When a claim is approved, the outstanding settlement position shall update.

When a payment is confirmed, the claim settlement projection shall update.

When a policy is amended, future coverage evaluations shall use the applicable effective policy version.

Expensive actuarial measurements may run asynchronously. Their freshness, completeness and processing status must remain visible.

Continuous reporting does not require creating a journal entry every second or eliminating formal regulatory reporting periods.

### 38\. Historical reconstruction

Insurance shall support both effective-time and recorded-time semantics.

| Historical question                             | Required answer                          |
| ----------------------------------------------- | ---------------------------------------- |
| Was this property insured on the incident date? | Applicable historical coverage           |
| What deductible applied?                        | Historical contractual deductible        |
| What was the original claim decision?           | Original decision and evidence           |
| What was outstanding last month?                | Historical confirmed settlement position |
| Which treaty covered the incident?              | Applicable historical reinsurance terms  |
| What premium was due?                           | Historical premium schedule              |
| What did the insurer know at the time?          | Recorded-time reconstruction             |

Backdated amendments and retrospective corrections shall preserve previous versions.

### 39\. Accounting integration

Insurance shall generate financial-effect candidates and authoritative operational evidence.

| Insurance event               | Potential accounting consideration               |
| ----------------------------- | ------------------------------------------------ |
| Policy issued                 | Applicable contract recognition assessment       |
| Premium becomes due           | Applicable contractual and accounting treatment  |
| Premium received              | Confirmed cash receipt                           |
| Claim incurred                | Applicable insurance liability recognition       |
| Claim approved                | Settlement obligation assessment                 |
| Claim paid                    | Settlement of applicable obligation              |
| Commission earned             | Acquisition cash flow or expense assessment      |
| Reinsurance coverage obtained | Applicable reinsurance recognition               |
| Recovery confirmed            | Applicable recoverable recognition               |
| Policy surrendered            | Applicable contract measurement or derecognition |

Accounting shall determine whether, when and how financial effects are recognised.

The Insurance domain shall not hardcode account numbers, accounting classifications or universal journal templates.

### 40\. Ledger Core integration

Insurance shall never duplicate Ledger Core's:

* Double-entry transaction engine.

* Authoritative financial balances.

* Journal validation.

* Atomic posting.

* Financial transaction immutability.

* Idempotent financial recording.

* Cryptographic verification.

* Financial recovery mechanisms.

* Financial reconciliation authority.

An insurance claim is not a journal entry.

A premium quotation is not recognised revenue.

A projected insurance liability is not necessarily a posted liability.

A settlement instruction is not confirmation that money has moved.

### 41\. Monetary and numerical precision

The existing claims implementation already uses `vimbai_common::Money`. This shall be preserved and strengthened.

| Quantity                | Required representation                          |
| ----------------------- | ------------------------------------------------ |
| Premium                 | Exact Money                                      |
| Claim amount            | Exact Money                                      |
| Deductible              | Exact Money                                      |
| Sum insured             | Exact Money                                      |
| Coverage limit          | Exact Money                                      |
| Confirmed settlement    | Exact Money                                      |
| Reinsurance recoverable | Exact Money or appropriately identified estimate |
| Participation share     | Validated exact ratio                            |
| Actuarial probability   | Validated numerical representation               |
| Projected claims        | Precision-aware estimate                         |
| Reserve estimate        | Monetary estimate with provenance                |

The six-decimal monetary wire boundary shall be respected.

Internal monetary precision shall follow the authoritative common Money implementation. Final settlement rounding shall follow the applicable currency and contractual rules.

The current unconditional two-decimal settlement rounding must be corrected.

### 42\. Concurrency and aggregate coverage

Insurance must prevent concurrent claims from consuming the same remaining coverage.

Consider a policy with an annual aggregate limit of $100,000 and $80,000 already consumed.

Annual aggregate coverage

### $100,000

Previously consumed

$80,000

Claim A reservation

$15,000

Remaining available

$5,000

Concurrent claim B

Requests $10,000

Limit conflict

Claim B cannot independently consume $10,000 against the original $20,000 available coverage.

Insurance defines coverage reservation and utilisation invariants.

Application orchestration and Database provide the atomic transaction or appropriate distributed coordination.

Reservations shall support confirmation, release, expiry where appropriate and recovery after interruption.

### 43\. Idempotency and duplicate claims

Insurance shall distinguish duplicate requests from potentially duplicate insured events.

Submitting the same operation twice must not create two claims or two settlement instructions.

However, two legitimate claims arising from the same event may be valid.

Idempotency shall use stable operation identities and payload consistency checks. Duplicate-claim detection shall use evidence-based signals and authorised review.

### 44\. End-to-end security

Insurance contains financial, personal, medical, legal and commercial information.

| Operation                 | Required protection                             |
| ------------------------- | ----------------------------------------------- |
| View policy               | Applicable scope authorisation                  |
| Issue policy              | Authorised underwriting and issuance capability |
| Change coverage           | Contractual authority and approval              |
| Change beneficiary        | Verified authority and applicable conditions    |
| Submit claim              | Claimant entitlement                            |
| Investigate claim         | Restricted investigative access                 |
| View medical evidence     | Purpose-specific authorisation                  |
| Approve settlement        | Applicable claims authority                     |
| Confirm payment           | Trusted financial evidence                      |
| Change reinsurance treaty | Applicable governance approval                  |
| Override decision         | Explicit exception authority                    |

Insurance shall consume authoritative Security, Identity, RBAC and ABAC context.

It must not implement another authentication, encryption or access-control engine.

Sensitive information shall not be exposed in unrestricted logs, error messages, analytics or synchronisation payloads.

### 45\. Offline-first insurance

| Capability                                      | Offline support                                                    |
| ----------------------------------------------- | ------------------------------------------------------------------ |
| View cached policies                            | Yes                                                                |
| View cached coverage                            | Yes, with freshness information                                    |
| Capture insurance applications                  | Yes                                                                |
| Capture claim notifications                     | Yes                                                                |
| Photograph supporting documents                 | Yes                                                                |
| Prepare provisional claim assessments           | Yes                                                                |
| Run available local actuarial calculations      | Where supported                                                    |
| Confirm global aggregate limits                 | Requires authoritative coordination                                |
| Verify external medical or provider information | Depends on evidence availability                                   |
| Confirm payment                                 | Requires trusted settlement evidence                               |
| Issue binding coverage                          | Only under applicable delegated authority and validated conditions |

Offline claim submission shall not automatically establish that an insurer has received or accepted the claim.

Vimbai shall distinguish locally captured, synchronised, acknowledged and confirmed records.

### 46\. Multimodal and OCR integration

The Insurance domain shall consume Vimbai's proposed Multimodal and OCR+ capabilities.

Supported workflows may include importing paper insurance policies, extracting policy numbers, capturing damaged-property photographs, reading repair quotations, extracting medical invoices and migrating historical claims registers.

Extracted information shall remain provisional until validated.

OCR and multimodal interpretation must not independently approve insurance claims, alter contractual terms or create financial postings.

### 47\. Federated insurance infrastructure

Independent insurers, brokers, reinsurers, policyholders and service providers may operate their own Vimbai deployments.

Authorised information exchange shall support policy verification, claim notification, reinsurance bordereaux, settlement references and coverage certificates.

Each participant retains its own authoritative records.

Federation must not require a central Vimbai operator to control every insurance contract or transaction.

Failure of one insurer or deployment must not bring down other organisations.

### 48\. Insurance across Vimbai Books

Personal

Life, health, motor and personal property policies.

Household

Shared property, dependants and family protection.

Community

Collective protection and member coverage.

Sole trader

Business assets, liability and income protection.

Company

Commercial policies or full insurer operations.

Government

Public insurance and social protection programmes.

Adding another Book shall require an applicable insurance profile, not rewriting the Insurance crate.

Commercial feature entitlements shall be supplied by Monetization.

Insurance functionality must remain within the applicable Book context.

### 49\. User interface

### 49.1 Policyholder experience

### Insurance

Personal Book · Illustrative interface

Active policies

### 4

Monthly premiums

### $85

My policies

Motor insuranceComprehensive coverage

$30/month

Health insuranceMedical coverage

$25/month

Property insuranceBuilding and contents

$20/month

Life insuranceLife protection

$10/month

Add policy

Claims

Renewals

### 49.2 Insurer experience

### Insurance operations

Company Book · Illustrative insurer interface

Active policies

### 128,450

Written premiums

### $18.4M

Open claims

### 2,340

Combined ratio

### 91.2%

Operations

Policies

Underwriting

Premiums

Claims

Reinsurance

Reports

Actuarial

Risk

Products

Claims activity

These are conceptual interfaces, not existing Vimbai screens or actual insurer data.

### 50\. International standards and regulatory frameworks

Insurance shall accommodate applicable frameworks through versioned profiles.

| Framework                      | Relevant integration                                   |
| ------------------------------ | ------------------------------------------------------ |
| IFRS 17                        | Insurance contract accounting                          |
| IFRS 9                         | Applicable financial instruments                       |
| IFRS 7                         | Applicable financial instrument disclosures            |
| IAS 19                         | Applicable employee benefit arrangements               |
| IPSAS                          | Applicable public-sector arrangements                  |
| IAIS Insurance Core Principles | Insurance supervision and governance                   |
| Solvency II                    | Applicable insurance capital and solvency requirements |
| Insurance Capital Standard     | Applicable internationally active insurance groups     |
| ISO 31000                      | Risk management                                        |
| ISO 27001                      | Information security management                        |
| AAOIFI standards               | Applicable Islamic insurance arrangements              |
| National insurance legislation | Licensing, conduct and insurance obligations           |
| National tax legislation       | Premium taxes, levies and other applicable taxation    |

Applicable standards, versions, effective dates and jurisdictional requirements must be verified during implementation.

Supporting a regulatory profile does not itself establish that an insurer is licensed, solvent or compliant.

### 51\. Resilience and failure handling

| Failure                          | Required behaviour                                          |
| -------------------------------- | ----------------------------------------------------------- |
| Missing policy                   | Claim remains unresolved rather than automatically approved |
| Missing coverage evidence        | Coverage evaluation remains indeterminate                   |
| Actuarial calculation failure    | Preserve previous valid result and expose failure           |
| Duplicate claim request          | Return applicable existing operation result                 |
| Concurrent coverage consumption  | Enforce aggregate limit invariants                          |
| Payment provider failure         | Preserve unpaid settlement obligation                       |
| Database interruption            | Recover committed operations                                |
| Synchronisation conflict         | Preserve conflicting evidence                               |
| Reinsurance provider unavailable | Preserve recoverable and confirmation status                |
| Invalid monetary input           | Reject invalid operation                                    |
| Projection corruption            | Rebuild from authoritative records                          |
| Missing group information        | Explicitly identify incomplete reporting                    |
| Organisation failure             | Isolate affected organisation                               |

Insurance must never silently convert missing information into confirmed coverage, approved claims or completed payments.

### 52\. Scalability and resource management

Single mobile devicePersonal policies and offline claim capture.

CommunityShared insurance schemes and member enrollment.

Commercial organisationCorporate coverage and claims administration.

National insurerHigh-volume policies, premiums and claims.

International insurance groupDistributed insurance portfolios and reinsurance.

Insurance shall support cursor-based pagination, incremental projections, partition-aware processing, configurable batching, streaming imports, bounded memory, cancellation and backpressure.

The existing fixed claim retrieval limit of 500 shall be removed.

There shall be no hardcoded business limits restricting the number of policies, claims, insured parties, beneficiaries, products, treaties, organisations or coverage components.

Configurable operational resource limits remain necessary to protect availability and prevent abuse.

### 53\. Migration of existing implementations

The migration shall expand the existing implementation rather than establish a permanent parallel claims system.

| Existing component                | Proposed disposition                                                                |
| --------------------------------- | ----------------------------------------------------------------------------------- |
| finance/src/insurance_claims.rs   | Consolidate insurance claims functionality into Insurance                           |
| file_claim()                      | Migrate to validated claim intake                                                   |
| claims()                          | Migrate to scoped, paginated claim queries                                          |
| process_claim()                   | Replace with assessment, adjudication and settlement workflows                      |
| INSURANCE_CLAIM records           | Preserve identities and migrate authoritative storage contracts                     |
| Existing Money arithmetic         | Preserve and strengthen                                                             |
| Existing settlement formula       | Retain as a specific contractual calculation method                                 |
| Existing supporting document JSON | Migrate to validated document references                                            |
| Existing regression tests         | Preserve and expand                                                                 |
| equity_payroll/src/pension.rs     | Retain pension accounting responsibility; reconcile actuarial boundaries separately |
| platform/identity/src/claims.rs   | Leave unchanged; identity claims are unrelated to insurance claims                  |

### 53.1 Historical migration rules

Legacy claim statuses shall be preserved without inventing missing financial evidence.

For example:

* An existing `approved` claim must not automatically become a confirmed paid claim.

* A legacy zero coverage limit must retain its original uncapped interpretation where established.

* Missing policy records must be marked unresolved.

* Historical deductible calculations must retain their original calculation basis.

* Supporting document strings must not be treated as verified documents merely because they were stored.

* Historical decisions must not be silently recalculated using new policy rules.

After migration, there shall be one authoritative insurance claims register.

### 54\. Proposed dependency architecture

The initial manifest foundation may be:

```toml
[package]
name = "vimbai_insurance"
version.workspace = true
edition.workspace = true
license.workspace = true
description = "Universal insurance policy, coverage, claims and reinsurance infrastructure."

[dependencies]
vimbai_common = { path = "../../common" }
```

The crate shall enforce:

```rust
#![forbid(unsafe_code)]
```

The proposed Actuarial foundation must not be added as an assumed working Rust dependency merely because its design document exists.

Additional dependencies shall be introduced after verifying their actual package names, paths, interfaces and architecture-layer compatibility.

Direct domain-to-domain dependencies shall not be introduced simply to access internal domain records.

Application orchestration shall coordinate the cross-domain operations.

### 55\. Fundamental insurance invariants

| Invariant             | Requirement                                             |
| --------------------- | ------------------------------------------------------- |
| Policy identity       | Every policy has stable identity                        |
| Contract integrity    | Coverage derives from applicable contractual terms      |
| Historical integrity  | Previous policy versions remain reconstructable         |
| Product integrity     | Issued contracts retain applicable product versions     |
| Coverage integrity    | Claims use applicable coverage conditions               |
| Limit integrity       | Concurrent operations cannot exceed applicable coverage |
| Premium integrity     | Contractual premium schedules remain traceable          |
| Claim integrity       | Claims preserve original submissions and evidence       |
| Decision integrity    | Decisions have reasons and authority                    |
| Benefit integrity     | Benefits require applicable entitlement                 |
| Settlement integrity  | Approval does not imply payment                         |
| Recovery integrity    | Recoveries remain traceable                             |
| Reinsurance integrity | Treaty allocations follow contractual conditions        |
| Monetary integrity    | Authoritative amounts use exact Money                   |
| Actuarial integrity   | Actuarial mathematics is not duplicated                 |
| Risk integrity        | Enterprise risk assessment is not duplicated            |
| Accounting integrity  | Recognition remains under Accounting                    |
| Ledger integrity      | No competing financial ledger                           |
| Security integrity    | Sensitive information remains protected                 |
| Scope integrity       | Book and organisation boundaries are enforced           |
| Idempotency           | Repeated operations cannot duplicate financial effects  |
| Recoverability        | Interrupted operations remain recoverable               |

### 56\. Testing and verification

### Insurance acceptance checklist

0/47

Product versioning

Policy issuance

Policy amendment and renewal

Historical coverage evaluation

Coverage exclusions

Deductible application

Aggregate coverage limits

Concurrent claim reservations

Underwriting authority

Premium schedules

Premium reconciliation

Claims intake

Claims investigation

Claims adjudication

Partial claim approval

Settlement confirmation

Claims appeals and reopening

Beneficiary entitlement

Life insurance

Health insurance

Property and motor insurance

Agricultural insurance

Parametric insurance

Group insurance

Microinsurance

Mutual insurance and Takaful

Social insurance

Quota-share reinsurance

Excess-of-loss reinsurance

Retrocession

Coinsurance allocation

Recovery and subrogation

Actuarial integration

Reserve inputs

IFRS 17 integration

Risk integration

Accounting integration

Ledger integration

Exact monetary arithmetic

Continuous processing

Historical reconstruction

Offline conflict handling

Organisation isolation

Security and privacy

Crash recovery

Legacy migration

Performance benchmarking

Proposed acceptance criteria, not completed implementation tests.

Testing shall include unit tests, integration tests, property-based tests, mathematical conformance, regression testing, concurrency testing, fault injection, security verification, migration verification and performance benchmarks.

### 57\. Per-file engineering contracts

Every substantive source file shall have an individual design contract following the applicable repository engineering standards.

| Required section      | Content                                      |
| --------------------- | -------------------------------------------- |
| PURPOSE               | Why the file exists                          |
| STATUS                | Current design and implementation readiness  |
| RESPONSIBILITIES      | Authoritative functionality                  |
| NON_RESPONSIBILITIES  | Explicit ownership boundaries                |
| DEPENDENCIES          | Permitted dependencies                       |
| INTERFACES            | Public and internal contracts                |
| INPUTS                | Validated inputs                             |
| OUTPUTS               | Defined results                              |
| INVARIANTS            | Conditions that must always hold             |
| MONETARY_PRECISION    | Exact monetary requirements                  |
| CONTRACTUAL_SEMANTICS | Applicable insurance contract rules          |
| TEMPORAL_SEMANTICS    | Historical and effective-time requirements   |
| SECURITY              | Authorisation and protection                 |
| CONCURRENCY           | Concurrent operation behaviour               |
| FAILURE_HANDLING      | Explicit failure conditions                  |
| RECOVERY              | Interrupted operation recovery               |
| RESOURCE_MANAGEMENT   | Computational constraints                    |
| COMPATIBILITY         | Existing consumer and migration requirements |
| VERIFICATION          | Required tests and evidence                  |
| FREEZE_CRITERIA       | Conditions for design approval               |

No empty placeholder file shall be represented as a completed insurance capability.

### 58\. Implementation roadmap

| Phase | Required work                                                   |
| ----- | --------------------------------------------------------------- |
| 1     | Complete repository engineering constitution inspection         |
| 2     | Audit existing insurance claims consumers and storage contracts |
| 3     | Reconcile Actuarial, Contracts, Risk and Liabilities designs    |
| 4     | Establish canonical insurance interfaces                        |
| 5     | Implement foundational insurance types                          |
| 6     | Implement extensible product configuration                      |
| 7     | Implement authoritative policy administration                   |
| 8     | Implement coverage evaluation                                   |
| 9     | Implement underwriting                                          |
| 10    | Integrate actuarial pricing                                     |
| 11    | Implement quotations                                            |
| 12    | Implement premium administration                                |
| 13    | Migrate existing insurance claims                               |
| 14    | Implement claims investigation                                  |
| 15    | Implement adjudication                                          |
| 16    | Implement settlement coordination                               |
| 17    | Implement benefits and recoveries                               |
| 18    | Expand life insurance                                           |
| 19    | Expand health and disability insurance                          |
| 20    | Expand property, casualty and motor insurance                   |
| 21    | Expand agricultural and commercial insurance                    |
| 22    | Implement parametric insurance                                  |
| 23    | Implement group insurance                                       |
| 24    | Implement microinsurance                                        |
| 25    | Implement mutual insurance and Takaful                          |
| 26    | Implement social insurance                                      |
| 27    | Implement proportional reinsurance                              |
| 28    | Implement non-proportional reinsurance                          |
| 29    | Implement coinsurance and retrocession                          |
| 30    | Implement distribution and commissions                          |
| 31    | Implement insurance portfolios and contract groups              |
| 32    | Integrate actuarial reserving                                   |
| 33    | Integrate applicable IFRS 17 measurements                       |
| 34    | Integrate Risk, Investment and Treasury                         |
| 35    | Integrate Accounting and Ledger Core                            |
| 36    | Implement continuous insurance reporting                        |
| 37    | Implement historical reconstruction                             |
| 38    | Implement offline and federated workflows                       |
| 39    | Complete security and concurrency verification                  |
| 40    | Complete migration and compatibility verification               |
| 41    | Complete individual file design contracts                       |
| 42    | Establish D4 design readiness                                   |
| 43    | Complete production implementation and verification             |

### 59\. Current readiness assessment

Dedicated Insurance domain

Does not exist

Repository crate enumeration

Verified

Existing insurance claims source

Fully inspected

Existing claims regression tests

Inspected

Finance module exports

Inspected

Actuarial design introduction

Inspected

Contracts design introduction

Inspected

Risk design introduction

Inspected

Liabilities design introduction

Inspected

Existing implementation weaknesses

Identified

Expanded Insurance architecture

Proposed

Complete consumer audit

Outstanding

Complete cross-crate reconciliation

Outstanding

Individual file design contracts

Pending

D4 design readiness

Not established

Production readiness

Not verified

### 60\. Final architectural mandate

The fundamental separation across Vimbai shall remain:

| Fundamental question                                                                                     | Responsible component |
| -------------------------------------------------------------------------------------------------------- | --------------------- |
| What resources exist?                                                                                    | Assets                |
| Who owns those resources?                                                                                | Ownership             |
| What obligations exist?                                                                                  | Liabilities           |
| What contractual terms apply?                                                                            | Contracts             |
| What mathematical uncertainty exists?                                                                    | Statistics            |
| What are the actuarial probabilities and projections?                                                    | Actuarial             |
| What risks exist and how should they be managed?                                                         | Risk                  |
| What protection exists, who is covered, what premiums are due, and what claims and benefits are payable? | Insurance             |
| How are supporting resources invested?                                                                   | Investment            |
| How are payments and liquidity coordinated?                                                              | Treasury              |
| What regulations apply?                                                                                  | Compliance            |
| How are resources protected?                                                                             | Security              |
| How are financial effects recognised?                                                                    | Accounting            |
| Where are authoritative financial transactions recorded?                                                 | Ledger Core           |
| How can these components produce useful insights?                                                        | Intelligence          |

The Insurance crate should become a complete insurance administration infrastructure rather than merely a claims calculator.

It should be capable of supporting a person managing funeral insurance on an offline mobile device, a farmer managing crop insurance, a community operating a mutual protection scheme, a national health insurer or an international insurance and reinsurance group.

One authoritative insurance policy register per applicable authority. One authoritative claims register. One actuarial mathematical foundation. One enterprise risk-management infrastructure. One authoritative financial ledger.

### Verification limitations

I inspected the actual repository at the pinned commit, completed the crate directory enumeration, read the entire existing insurance claims source file and its tests, and inspected the Finance module exports.

I also inspected the introductory portions of the existing Actuarial, Contracts, Liabilities and Risk design documents.

However, their complete contents, every insurance-related consumer, storage schema, repository engineering instruction and cross-crate interface have not yet been audited. The expanded directory structure, package name and proposed interfaces are architectural decisions, not existing implementations.



## Candidate 121: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/domains/insurance/INSURANCE-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/insurance/INSURANCE-DESIGN.md#L64). The pinned owner separates Insurance administration from Actuarial mathematics, Risk, Contracts, Accounting or Ledger Core. Historical archive target counts are planned scope, not completed coverage.

Reconciliation rule: An original quote edition and a subsequent reviewed quote edition retain their own assumptions and cannot overwrite each other. The quote descriptor is not bound coverage. See [I02](INSURANCE-ACCEPTANCE-164.md#i02) (NotRun).

File-specific proposed acceptance (NotRun): Two fictional quote editions Q1 and Q2 contain distinct amounts, while a separate policy descriptor has no observed bound status. Keep Q1 and Q2 readable and do not promote either to coverage, cash or a financial posting.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns insurance policy, coverage and claims target design.

## Does not own

This file does not own external disbursement or neighboring authority.

## Invariants

Revision 68 source evidence: Pinned source rust/crates/domains/insurance/INSURANCE-DESIGN.md (blob d21c500615293ccf9dfa48a72ca464d02faf185c): The pinned owner tree names future Rust modules, but has no Insurance Cargo package. Legacy Finance claims implementation is referred to as a migration candidate.

Required behavior: Capture canonical policy revisions, reserve limits once, and keep assessment, adjudication, payment and posting distinct.

Revision 36 source observation at 2187ba166dcc (blob d21c500615293ccf9dfa48a72ca464d02faf185c): This directory has no Cargo manifest or Rust implementation at the pin. Finance owns the current claim compatibility routes.
Proposed protected behavior: Qualify against an immutable policy revision in force at the incident cut; separate eligibility, quantified decision, liability, externally observed payment, and application.

## Integration

```text
authorized policy, plan and financial evidence
   ↓
scoped insurance or pension authority
   ↓
authorized readers and financial consumers
```

## Scalability

No semantic limit is imposed on eligible participants, effects or exact amount precision. Set per-scope resource budgets.

## Determinism

Freeze approved revisions and deterministic ordering at the entitled cut.

## Resource safety

Use Safe Rust with native bounded work. Never delete committed evidence to recover capacity.

## Errors

Distinguish missing, refused, conflict and unknown effect.

## Serialization

Retain proof references rather than raw medical or claimant documents.

## Testing

Proposed acceptance IDs IP01, IP02, IP03, IP04, IP05, IP06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IPX01 (NotRun): Loss occurred before a later coverage endorsement was recorded. Expected: Evaluate under governing effective and recorded versions with explicit retroactive terms; both decisions remain reconstructible. IPX02 (NotRun): Three policies encode zero limit, explicitly uncapped limit and unknown limit. Expected: Zero pays none under a zero-cap fixture; uncapped uses remaining terms; unknown blocks qualification. Legacy zero meaning is preserved separately. IPX03 (NotRun): Two concurrent covered claims of USD60 compete against USD100 available aggregate. Expected: At most USD100 is reserved or approved; loser receives version conflict or explicit partial decision according to current rules. IPX05 (NotRun): Approval is USD850 but only USD300 authoritative cash confirmation is present. Expected: Show USD300 confirmed and USD550 outstanding. Approval, payment, and posting each require independent evidence.


---





---

### Revision 36: protected claims contract

This is a versioned target, not a claim about deployed behavior or jurisdictional rules. The compatibility path stays in Finance, including both HTTP mounts, the historical list/response shapes, the local status, and the legacy zero-limit interpretation. New Insurance authority is outside the compatibility path. Do not register an empty crate or move existing records just to mirror the proposed tree.

**Command and result.** A protected adjudication receives the authorized Book and company scope, claim ID, expected claim version, original operation ID, immutable loss evidence references, immutable effective policy and endorsement versions, the risk/coverage selection, exact nonnegative Money in one settlement currency, approval reference if required, and policy-versioned valuation and rounding references. The service resolves the policy at the incident cut, does not trust the supplied policy revision alone, and verifies exclusions, policy conditions, active coverage and applicable aggregate erosion using entitled evidence. Preserve insurer and insured perspectives separately; no shared display field grants access to the other party's claim or policy.

**Limit algebra.** Limit is Finite(nonnegative exact Money), ExplicitUnlimited, or Unknown. Unknown produces an incomplete candidate without an approvable amount. Finite zero produces zero, even without a deductible. Missing loss or deductible, with no explicit no-deductible rule, is incomplete. Reject negative inputs and mismatched currencies before effects; approved currency conversion is a separately auditable input. Apply only the ordered deductions specified by the immutable rule version: in IP01 that is cap then deductible then floor at zero, not a global insurance formula. For aggregate exhaustion, read usage with the same policy version and atomically reserve the qualified amount alongside approval so competing claims cannot reuse capacity. Release or correct by append, with original reservation reference. Any residual cents follow the frozen policy's rounding and deterministic tie-break, not ordering from a hash map or event arrival. Ratio is optional and undefined for a zero base; it never governs coverage.

**Transitions.** Draft is offline and non-authoritative. Admitted records evidence but does not qualify coverage. Adjudicated records the rule result; approval records an authorized decision and any reservation. A denial includes a reviewable reason and changes no payment state. Accounting decides recognition of the liability or asset for the applicable perspective; only a verified durable ledger receipt proves posting. An external settlement observation carries provider identity, counterparty, currency, amount and stable reference; separately applying it to the obligation reduces the outstanding amount atomically. Partial application is permitted under policy, excess stays unapplied, duplicate observation cannot consume remaining balance, and reversal preserves the original. No Vimbai disbursement. Sensitive documents stay in authorized document storage; claim views expose only policy-approved projections.

**Commit and recovery.** All changes carry owner-scoped operation key, canonical input digest, expected version and result receipt; commit state plus receipt together or reject with no effect. Verify authorization again before returning the original result on same-key replay. Same key/different bytes is Conflict. Timeout after possible commit is Unknown until owner lookup; never retry using a new key. Independent external or ledger failure is not an undo of a committed adjudication. Use a durable handoff and retry the owner effect by its own stable key. For scan/export, page the authorized filtered snapshot using an ordered stable ID tie-break and an opaque scope-bound cursor; resource exhaustion is an explicit resumable result.

**Migration.** Inventory original keys, policy numbers, descriptions, stored amounts and statuses without changing bytes. Map stable IDs and restricted attachments separately. Preserve missing/ambiguous zero with original encoding and source digest; require explicit owner attestation before mapping to Finite(0) or ExplicitUnlimited. Legacy approved yields no migrated payout, approval authority, or booking evidence. Compare authorized old and new readers per scope and keep the legacy route until parity and cutover tests pass; after new protected effects exist, fall back to qualified read-only/forward repair if old writer cannot preserve them.


#### Revision 68: Recovery evidence

Pinned source rust/crates/domains/insurance/INSURANCE-DESIGN.md (blob d21c500615293ccf9dfa48a72ca464d02faf185c): The pinned owner tree names future Rust modules, but has no Insurance Cargo package. Legacy Finance claims implementation is referred to as a migration candidate.

Proposed: Capture canonical policy revisions, reserve limits once, and keep assessment, adjudication, payment and posting distinct.

Acceptance: IPX01 (NotRun): Loss occurred before a later coverage endorsement was recorded. Expected: Evaluate under governing effective and recorded versions with explicit retroactive terms; both decisions remain reconstructible. IPX02 (NotRun): Three policies encode zero limit, explicitly uncapped limit and unknown limit. Expected: Zero pays none under a zero-cap fixture; uncapped uses remaining terms; unknown blocks qualification. Legacy zero meaning is preserved separately. IPX03 (NotRun): Two concurrent covered claims of USD60 compete against USD100 available aggregate. Expected: At most USD100 is reserved or approved; loser receives version conflict or explicit partial decision according to current rules. IPX05 (NotRun): Approval is USD850 but only USD300 authoritative cash confirmation is present. Expected: Show USD300 confirmed and USD550 outstanding. Approval, payment, and posting each require independent evidence.

#### Revision 68: Policy, claim and settlement evidence protocol

**Policy scope.** Bind policy and claim identities to tenant, Book, insurer, insured interest and claimant role. A coverage evaluation request contains `(operation_id, immutable_request_digest, claim_id, policy_id, policy_revision, insured_interest, event_time, reporting_time, evidence_cut)`. Select the contract's declared trigger and distinguish effective and recorded time. If the necessary version or authority cannot be proven, return insufficient evidence rather than selecting the latest policy.

**Cap, assessment and decision.** A qualified coverage limit is Capped(exact Money), Uncapped(with affirmative provenance) or Unknown(with reason). Capped zero is not Uncapped. Preserve legacy Finance behavior at legacy interfaces and migrate ambiguous records through scoped policy evidence; do not guess caps. Reserve both applicable sublimit and aggregate against an expected revision before committing a protected approval. Apply configured cost-sharing order exactly and retain calculation input versions. A claim estimate, assessment, authorised decision, payment instruction, actual cash confirmation, application and Ledger Services receipt are separate facts. Use a staged durable coordination journal if the authorities cannot share one transaction.

**Partial settlement and replay.** Validate exact currency, amount, installment, beneficiary, claim and owner receipt before applying cash. For an approved amount of USD850 and verified application of USD300, report USD550 still outstanding. No new settlement identifier after a lost response: recover original owner receipt by scoped operation ID; unknown means unknown, not succeeded or failed. Appeals, reversals and recovery credits append records, preserving original evidence and restricting sensitive disclosure to authorised actors and fields.

### Rev164: Insurance file-level implementation readiness

The pinned map contains 866 Rust paths. This overlay adds the remaining 771 colocated contracts and preserves original source and design content. [Acceptance and compatibility](INSURANCE-ACCEPTANCE-164.md) documents the qualified boundary; new acceptance is NotRun. This area is design-only at the pin. No source or workflow changed.
