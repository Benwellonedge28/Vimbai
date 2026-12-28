**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI NPO

### Comprehensive non-profit organisation domain design specification

Target directory: `rust/crates/domains/npo/` Existing package: `vimbai_service_npo` Target readiness: D4 — implementation readiness Architecture: Offline-first, modular, distributed, secure, resilient and internationally applicable.

Vimbai NPO shall become a comprehensive non-profit organisation management and fund-accountability engine capable of supporting everything from a small community charity operating on an offline smartphone to an international humanitarian organisation operating across hundreds of jurisdictions.

The existing crate shall be expanded rather than replaced with a separate NPO V2 implementation.

The crate must not duplicate Ledger Core, Accounting, Budgeting, Assets, Payroll, Risk, Compliance, Audit, Treasury, Identity, Invoicing or other authoritative components.

### PART I — REPOSITORY VERIFICATION

### 1\. Existing repository structure

I inspected the actual Vimbai repository using the Repository Manager.

Verified commit: `5f179981658b2badbd33d787efbd085e7e8910d4`

[View the existing NPO crate](https://github.com/Benwellonedge28/Vimbai/tree/5f179981658b2badbd33d787efbd085e7e8910d4/rust/crates/domains/npo)

```text
rust/crates/domains/npo/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── npo.rs
    └── npo_scale.rs
```

### 146,057 bytes

Existing Rust source across three files

npo_scale.rs

103,404 bytes

npo.rs

41,647 bytes

lib.rs

1,006 bytes

The existing crate is substantial. Its two primary implementation files should be decomposed into maintainable subsystems while preserving their valid existing functionality.

### 2\. Existing package manifest

```toml
[package]
name = "vimbai_service_npo"
version = "0.1.0"
edition = "2021"

[dependencies]
serde_json = { workspace = true }
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
vimbai_service_offline_sync = {
    path = "../../platform/offline-sync"
}

[dev-dependencies]
serde_json = { workspace = true }
```

The existing package name shall be retained.

The manifest's package version and edition should be reconciled with the workspace's authoritative configuration.

The crate already prohibits unsafe Rust:

```rust
#![forbid(unsafe_code)]
```

### 3\. Existing architectural intent

The actual `lib.rs` establishes that two previously separate non-profit services were combined into one crate to prevent duplication of fund arithmetic.

| Existing module | Responsibility                                                                                                   |
| --------------- | ---------------------------------------------------------------------------------------------------------------- |
| npo.rs          | Funds, restrictions, donations, grants, donors, projects, programmes, budgets, governance, impact and statements |
| npo_scale.rs    | Organisations, branches, Books, creditors, payroll-side records and consolidation                                |

The source also establishes two important principles:

* Fund balances must not be accepted directly from callers.

* Vimbai records financial activity rather than transferring money.

Both principles shall be preserved.

### 4\. Verified existing functionality

### 4.1 `npo.rs`

| Subsystem         | Existing functions                                                                                   |
| ----------------- | ---------------------------------------------------------------------------------------------------- |
| Funds             | create_npo_fund, list_npo_funds, get_npo_fund                                                        |
| Fund transactions | record_fund_transaction, fund_transactions                                                           |
| Restrictions      | restrict_fund                                                                                        |
| Net assets        | net_assets_of, create_net_assets, net_assets_on                                                      |
| Donations         | create_donation, list_donations                                                                      |
| Grants            | create_grant, list_grants, get_grant, record_drawdown                                                |
| Donors            | create_donor, list_donors, get_donor                                                                 |
| Projects          | create_project, list_projects, get_project                                                           |
| Programmes        | create_program, list_programs                                                                        |
| Budgets           | create_npo_budget, list_npo_budgets, add_budget_line                                                 |
| Internal controls | create_internal_control, list_internal_controls                                                      |
| Audit records     | create_audit_report, list_audit_reports                                                              |
| Impact            | create_program_metric, create_impact_measurement, analyse_sroi                                       |
| Volunteers        | create_volunteer_record, list_volunteer_records                                                      |
| Statements        | activities_of, create_statement_of_activities, statement_of_activities, create_statement_of_position |
| Assets            | describe_asset                                                                                       |

### 4.2 `npo_scale.rs`

The larger source file initially exceeded the Repository Manager's single-file reading limit. I subsequently retrieved all 103,404 characters using nine paginated reads.

The following functionality is present.

| Subsystem        | Existing functions                                                                        |
| ---------------- | ----------------------------------------------------------------------------------------- |
| Organisations    | create_org, list_orgs, get_org, update_org, org_features                                  |
| Branches         | create_branch, list_branches                                                              |
| Vendors          | add_vendor, list_vendors                                                                  |
| Revenue          | record_revenue, list_revenues                                                             |
| Purchases        | record_purchase, pay_purchase                                                             |
| Creditors        | report_creditors                                                                          |
| Receipts         | list_scale_receipts, verify_receipt, receipt_pdf                                          |
| Donors           | create_donor, list_donors                                                                 |
| Donations        | record_donation, list_donations                                                           |
| Pledges          | create_pledge, run_pledges                                                                |
| Expenses         | create_expense, list_expenses                                                             |
| Budgets          | upsert_budget                                                                             |
| Compliance       | create_compliance, list_compliance                                                        |
| Balance items    | create_balance_item                                                                       |
| Shareholders     | add_shareholder, list_shareholders                                                        |
| Directors        | add_director, list_directors                                                              |
| Dividends        | declare_dividend                                                                          |
| Equity           | report_equity, public_holdings                                                            |
| Partnerships     | add_scale_partner, list_partners, partner_draw, report_capital_accounts                   |
| Reporting        | report_activities, report_functional, report_position, report_budget, report_consolidated |
| Book integration | org_book, org_members, invite_org_member, link_org_book                                   |

### 5\. Existing architectural problems

The repository reveals that `npo_scale.rs` has expanded beyond non-profit organisations into general commercial organisations.

It currently accepts five organisation types:

```rust
const ORG_TYPES: [&str; 5] = [
    "nonprofit",
    "commercial",
    "partnership",
    "company",
    "plc",
];
```

It also contains 21 hardcoded feature sets and fixed USD-denominated organisation size classifications.

### 5.1 Required corrections

| Existing behaviour                        | Required architectural correction                               |
| ----------------------------------------- | --------------------------------------------------------------- |
| Commercial companies managed inside NPO   | Move general organisation management to its authoritative owner |
| Shareholder registers                     | Equity ownership                                                |
| Dividend declarations                     | Equity and Accounting                                           |
| Partner capital accounts                  | Equity and Accounting                                           |
| General creditor reporting                | Accounting                                                      |
| General vendor management                 | Procurement or authoritative counterparty management            |
| General revenue and expense recording     | Accounting                                                      |
| General organisation size classifications | Organisation policy                                             |
| Hardcoded feature sets                    | Monetization and capability policies                            |
| Fixed approval thresholds                 | Security and configurable approval policies                     |
| Embedded PDF generation                   | Documents infrastructure                                        |
| Fixed 2,000-record queries                | Indexed queries, pagination and streaming                       |
| Book membership operations                | Existing Book and membership authority                          |
| Duplicate donor and donation entry points | One authoritative NPO implementation                            |

The existing compatibility routes may remain during migration, but the duplicated business logic must not remain permanently.

### 6\. Financial correctness problems

Several limitations are explicitly documented in `npo.rs`.

| Current behaviour                                                     | Required correction                                                  |
| --------------------------------------------------------------------- | -------------------------------------------------------------------- |
| Fund balance begins with an initial amount                            | Opening balance must have authoritative accounting evidence          |
| Transactions are classified as contributions or disbursements         | Use explicit economic event classifications                          |
| Endowments accept only investment and appreciation                    | Apply actual endowment instrument and spending restrictions          |
| Net assets calculated from active fund totals                         | Reconcile against authoritative accounting balances                  |
| Statement of activities uses donations, grants and fund disbursements | Include all applicable recognised revenues, expenses and adjustments |
| Statement of financial position assumes no liabilities                | Include authoritative assets, liabilities and net assets             |
| Asset value equals acquisition cost                                   | Consume authoritative asset valuations                               |
| Impact and SROI results are not persisted                             | Support versioned, reproducible impact assessments                   |
| Fixed USD size classifications                                        | Configurable jurisdiction-aware classifications                      |

The current NPO financial position calculation is not sufficient for general-purpose non-profit financial reporting.

An organisation may have creditors, accrued expenses, deferred grant income, lease liabilities, employee obligations and other liabilities. These cannot be ignored.

### PART II — DOMAIN PURPOSE AND OWNERSHIP

### 7\. Supported organisations

Vimbai NPO shall support:

* Charities and charitable trusts.

* Foundations and philanthropic institutions.

* Non-governmental organisations.

* International non-governmental organisations.

* Religious organisations.

* Community-based organisations.

* Humanitarian organisations.

* Educational and research foundations.

* Environmental conservation organisations.

* Professional and membership associations.

* Cultural and sporting non-profit organisations.

* Endowment institutions.

* Grant-making foundations.

* Development organisations.

* Volunteer organisations.

* Federated non-profit networks.

* Public-benefit organisations.

* Social enterprises where non-profit activities are applicable.

Legal classifications shall be extensible rather than restricted to a fixed enumeration.

### 8\. Authoritative NPO responsibilities

The NPO crate shall own the specialised economic and operational concepts unique to non-profit organisations.

These include:

| Responsibility          | Scope                                               |
| ----------------------- | --------------------------------------------------- |
| Fund management         | Purpose-specific financial resources                |
| Donor restrictions      | Conditions imposed on donated resources             |
| Donations               | Contributions and associated evidence               |
| Grants                  | Grant agreements, conditions and drawdowns          |
| Endowments              | Principal preservation and spending restrictions    |
| Fundraising             | Appeals, campaigns and contribution commitments     |
| Donor stewardship       | Donor relationships and contribution history        |
| Programmes              | Mission-oriented activities                         |
| Beneficiaries           | Programme participation and assistance records      |
| Impact                  | Outputs, outcomes and social impact                 |
| Volunteer management    | Voluntary contributions of time and services        |
| Donor accountability    | Restricted-resource utilisation                     |
| Humanitarian assistance | Non-profit assistance and distribution records      |
| Non-profit governance   | Mission-specific governance obligations             |
| Fund reporting          | Restricted and unrestricted resource accountability |

### 9\. Non-duplication boundaries

| Component              | Authoritative responsibility                                  |
| ---------------------- | ------------------------------------------------------------- |
| ledger_core            | Immutable financial transactions and financial integrity      |
| Accounting             | Recognition, journals, financial statements and consolidation |
| Equity                 | Shares, dividends, capital and ownership                      |
| Budgeting              | Budget calculation, allocation and budgetary control          |
| Assets                 | Asset recognition, depreciation and valuation                 |
| Inventory              | Physical stock and inventory movements                        |
| Treasury               | Cash management and liquidity                                 |
| Investment             | Investment portfolios and investment calculations             |
| Payroll                | Employee compensation and payroll obligations                 |
| Finance                | Financial analysis and forecasting                            |
| Costing                | Cost allocation and programme costs                           |
| Invoicing              | Commercial billing and customer obligations                   |
| Identity               | Authoritative identity records                                |
| Organisation authority | Organisation structure and legal identity                     |
| Compliance             | Regulatory requirements and compliance decisions              |
| Audit                  | Independent audit and assurance                               |
| Security               | Security policies and approval enforcement                    |
| RBAC and ABAC          | Authorisation                                                 |
| Monetization           | Vimbai subscriptions and feature entitlements                 |
| Documents              | Document rendering, storage and general document lifecycle    |
| Runtime                | Execution, scheduling and resilience                          |
| Offline Sync           | Synchronisation and conflict resolution                       |
| Database adapters      | Persistence and transaction isolation                         |
| Application            | Cross-domain orchestration                                    |
| Common                 | Shared foundational and monetary types                        |

These ownership assignments are architectural targets. Exact package names and integration contracts must be verified against the corresponding repository components before implementation.

### 10\. Target architecture

Charities · Foundations · NGOs · Communities · International organisations

Application orchestration

### Vimbai NPO

Funds, restrictions and endowments

Donations, donors and fundraising

Grants and donor accountability

Programmes, projects and beneficiaries

Humanitarian assistance and volunteers

Impact measurement and stewardship

Non-profit governance and reporting

Accounting

Budgeting

Costing

Assets

Treasury

Compliance

Audit

Security

Identity

Ledger Core · Storage · Runtime · Common

This represents logical collaboration through approved interfaces, not unrestricted domain-to-domain imports.

### PART III — COMPREHENSIVE DIRECTORY STRUCTURE

### 11\. Crate root

```text
rust/crates/domains/npo/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── NPO-DESIGN.md
├── CHANGELOG.md
├── contracts/
├── policies/
├── standards/
├── profiles/
├── docs/
├── src/
├── tests/
├── benches/
└── examples/
```

### 12\. Foundation

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── npo_context.rs
│   ├── organisation_context.rs
│   ├── book_context.rs
│   ├── reporting_context.rs
│   ├── effective_date.rs
│   ├── provenance.rs
│   ├── version.rs
│   ├── invariants.rs
│   └── validation.rs
│
├── model/
│   ├── mod.rs
│   ├── fund.rs
│   ├── restriction.rs
│   ├── donation.rs
│   ├── donor.rs
│   ├── grant.rs
│   ├── programme.rs
│   ├── project.rs
│   ├── beneficiary.rs
│   ├── volunteer.rs
│   ├── endowment.rs
│   └── impact.rs
│
└── contracts/
    ├── mod.rs
    ├── commands.rs
    ├── queries.rs
    ├── repository.rs
    ├── accounting_provider.rs
    ├── budget_provider.rs
    ├── identity_provider.rs
    ├── asset_provider.rs
    ├── policy_provider.rs
    ├── evidence_provider.rs
    └── operation_outcome.rs
```

The model directory shall own shared NPO domain entities. Subsystems shall consume those entities rather than redefining them.

### PART IV — NON-PROFIT ORGANISATION PROFILES

### 13\. Organisation-specific configuration

```text
src/organisation/
├── mod.rs
├── npo_profile.rs
├── organisation_reference.rs
├── charitable_purpose.rs
├── mission.rs
├── vision.rs
├── legal_classification.rs
├── public_benefit_status.rs
├── registration_binding.rs
│
├── structure/
│   ├── mod.rs
│   ├── branch_binding.rs
│   ├── chapter_binding.rs
│   ├── regional_office_binding.rs
│   ├── affiliate_binding.rs
│   ├── federation_binding.rs
│   └── operating_scope.rs
│
├── classification/
│   ├── mod.rs
│   ├── classification_policy.rs
│   ├── organisation_category.rs
│   ├── activity_category.rs
│   ├── sector_classification.rs
│   └── classification_evidence.rs
│
└── lifecycle/
    ├── mod.rs
    ├── activation.rs
    ├── suspension.rs
    ├── mission_change.rs
    ├── dissolution_binding.rs
    └── charitable_asset_disposition.rs
```

The NPO profile extends an existing organisation.

It shall not create a competing organisation registry or independently manage commercial companies.

### PART V — FUND MANAGEMENT

### 14\. Fund subsystem

The existing fund implementation shall be expanded into:

```text
src/funds/
├── mod.rs
├── fund_registry.rs
├── fund_definition.rs
├── fund_code.rs
├── fund_purpose.rs
├── fund_classification.rs
├── fund_status.rs
├── fund_version.rs
│
├── types/
│   ├── mod.rs
│   ├── unrestricted.rs
│   ├── restricted.rs
│   ├── designated.rs
│   ├── operating.rs
│   ├── capital.rs
│   ├── endowment.rs
│   ├── emergency.rs
│   ├── reserve.rs
│   ├── scholarship.rs
│   ├── grant_fund.rs
│   ├── project_fund.rs
│   └── custom_fund.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── creation.rs
│   ├── activation.rs
│   ├── suspension.rs
│   ├── reclassification.rs
│   ├── closure.rs
│   ├── residual_balance.rs
│   └── archival.rs
│
├── balances/
│   ├── mod.rs
│   ├── opening_balance_binding.rs
│   ├── committed_balance.rs
│   ├── restricted_balance.rs
│   ├── available_balance.rs
│   ├── committed_expenditure.rs
│   ├── reserved_amount.rs
│   ├── pending_amount.rs
│   └── balance_reconciliation.rs
│
├── movements/
│   ├── mod.rs
│   ├── contribution.rs
│   ├── disbursement.rs
│   ├── allocation.rs
│   ├── transfer.rs
│   ├── restriction_release.rs
│   ├── investment_return_binding.rs
│   ├── adjustment.rs
│   └── reversal_binding.rs
│
└── queries/
    ├── mod.rs
    ├── fund_lookup.rs
    ├── fund_history.rs
    ├── fund_availability.rs
    ├── fund_utilisation.rs
    └── historical_fund_position.rs
```

### 15\. Fund accounting principles

A fund represents resources designated or restricted for an identifiable purpose.

It is not necessarily a separate bank account, legal entity or Book.

The fund shall retain:

* Purpose and governing conditions.

* Donor and grant references.

* Applicable restrictions.

* Effective dates.

* Accounting dimension references.

* Committed financial balance.

* Reservations and commitments.

* Eligible expenditure.

* Historical changes and approvals.

### 15.1 Authoritative fund balances

The NPO crate must not maintain a competing financial ledger.

Financial fund balances shall be derived from committed accounting transactions associated with the appropriate fund dimensions.

NPO-specific commitments and restrictions may be maintained separately, but they must reconcile with the authoritative financial state.

### Illustrative fund position

Committed financial balance

$100,000

Available for eligible expenditure

$60,000

Outstanding commitments

$25,000

Additional restricted reserve

$15,000

Illustrative non-overlapping resource categories. Actual availability depends on the applicable fund conditions and accounting evidence.

### PART VI — DONOR AND FUND RESTRICTIONS

### 16\. Restriction engine

```text
src/restrictions/
├── mod.rs
├── restriction_definition.rs
├── restriction_registry.rs
├── restriction_version.rs
├── restriction_context.rs
│
├── types/
│   ├── mod.rs
│   ├── purpose_restriction.rs
│   ├── time_restriction.rs
│   ├── geographic_restriction.rs
│   ├── beneficiary_restriction.rs
│   ├── expenditure_restriction.rs
│   ├── capital_restriction.rs
│   ├── principal_preservation.rs
│   ├── matching_requirement.rs
│   └── conditional_restriction.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── eligibility.rs
│   ├── permitted_use.rs
│   ├── prohibited_use.rs
│   ├── condition_evaluation.rs
│   ├── restriction_precedence.rs
│   ├── conflicting_conditions.rs
│   └── evaluation_explanation.rs
│
├── release/
│   ├── mod.rs
│   ├── purpose_satisfaction.rs
│   ├── time_expiry.rs
│   ├── donor_consent.rs
│   ├── regulatory_release.rs
│   ├── partial_release.rs
│   ├── release_evidence.rs
│   └── release_binding.rs
│
└── enforcement/
    ├── mod.rs
    ├── expenditure_guard.rs
    ├── allocation_guard.rs
    ├── transfer_guard.rs
    ├── exception_request.rs
    ├── approval_binding.rs
    └── violation_evidence.rs
```

A donor restriction shall not be removed merely because an administrator wants to use the resources elsewhere.

Restriction changes must follow the governing agreement, applicable law and authorised approval process.

Donor restrictions, board designations and regulatory restrictions must remain distinguishable.

### PART VII — DONATIONS AND CONTRIBUTIONS

### 17\. Donation subsystem

```text
src/donations/
├── mod.rs
├── donation_registry.rs
├── donation_reference.rs
├── donation_status.rs
├── donation_source.rs
├── donation_purpose.rs
│
├── types/
│   ├── mod.rs
│   ├── monetary.rs
│   ├── in_kind.rs
│   ├── anonymous.rs
│   ├── recurring.rs
│   ├── restricted.rs
│   ├── unrestricted.rs
│   ├── conditional.rs
│   ├── matching.rs
│   ├── legacy_gift.rs
│   ├── memorial_gift.rs
│   └── asset_gift.rs
│
├── acceptance/
│   ├── mod.rs
│   ├── gift_acceptance_policy.rs
│   ├── donation_validation.rs
│   ├── donor_condition_validation.rs
│   ├── prohibited_gift_binding.rs
│   ├── due_diligence_binding.rs
│   └── acceptance_decision.rs
│
├── allocation/
│   ├── mod.rs
│   ├── fund_allocation.rs
│   ├── programme_allocation.rs
│   ├── split_allocation.rs
│   ├── donor_designation.rs
│   ├── allocation_validation.rs
│   └── allocation_snapshot.rs
│
├── recognition/
│   ├── mod.rs
│   ├── contribution_fact.rs
│   ├── conditional_gift_fact.rs
│   ├── settlement_evidence.rs
│   ├── valuation_binding.rs
│   └── accounting_binding.rs
│
└── corrections/
    ├── mod.rs
    ├── donation_correction.rs
    ├── refund_binding.rs
    ├── rejected_donation.rs
    ├── reversed_donation.rs
    └── correction_history.rs
```

Vimbai records donations and their financial evidence. It does not independently receive, hold or transfer donor money.

### 18\. In-kind donations

```text
src/in_kind/
├── mod.rs
├── in_kind_contribution.rs
├── donated_goods.rs
├── donated_services.rs
├── donated_property.rs
├── donated_equipment.rs
├── donated_inventory.rs
├── donated_securities.rs
├── quantity_evidence.rs
├── condition_evidence.rs
├── valuation_reference.rs
├── inventory_binding.rs
├── asset_binding.rs
├── distribution_binding.rs
└── accounting_recognition_binding.rs
```

In-kind contributions may include food, medicine, clothing, buildings, vehicles, equipment, intellectual property and professional services.

Recognition and valuation must follow the applicable accounting framework. Not every donated service automatically qualifies for financial recognition.

### PART VIII — DONOR MANAGEMENT

### 19\. Donor stewardship

```text
src/donors/
├── mod.rs
├── donor_registry.rs
├── donor_reference.rs
├── donor_profile.rs
├── donor_classification.rs
│
├── relationships/
│   ├── mod.rs
│   ├── individual_donor.rs
│   ├── institutional_donor.rs
│   ├── foundation_donor.rs
│   ├── corporate_donor.rs
│   ├── government_donor.rs
│   └── anonymous_donor.rs
│
├── preferences/
│   ├── mod.rs
│   ├── communication_preferences.rs
│   ├── recognition_preferences.rs
│   ├── anonymity_preferences.rs
│   ├── designated_causes.rs
│   └── consent_binding.rs
│
├── stewardship/
│   ├── mod.rs
│   ├── contribution_history.rs
│   ├── donor_commitments.rs
│   ├── donor_reporting.rs
│   ├── acknowledgement_history.rs
│   ├── donor_engagement.rs
│   └── relationship_history.rs
│
└── lifecycle/
    ├── mod.rs
    ├── registration.rs
    ├── duplicate_detection.rs
    ├── profile_update.rs
    ├── inactivity.rs
    ├── archival.rs
    └── privacy_binding.rs
```

The existing donor functionality in `npo.rs` and `npo_scale.rs` shall converge into one authoritative subsystem.

Donors shall not be required to have Vimbai accounts.

### PART IX — PLEDGES AND FUNDRAISING

### 20\. Pledge management

```text
src/pledges/
├── mod.rs
├── pledge_registry.rs
├── pledge.rs
├── pledge_condition.rs
├── pledge_schedule.rs
├── pledge_status.rs
├── recurring_pledge.rs
├── conditional_pledge.rs
├── matching_pledge.rs
├── pledge_confirmation.rs
├── pledge_fulfilment.rs
├── partial_fulfilment.rs
├── missed_pledge.rs
├── pledge_cancellation.rs
├── pledge_expiry.rs
├── recognition_binding.rs
└── scheduler_binding.rs
```

A pledge is not automatically a received donation or available cash.

The accounting treatment of a pledge shall depend on its enforceability, conditions and applicable accounting principles.

### 21\. Fundraising campaigns

```text
src/fundraising/
├── mod.rs
├── campaign.rs
├── campaign_registry.rs
├── campaign_objective.rs
├── campaign_target.rs
├── campaign_period.rs
│
├── appeals/
│   ├── mod.rs
│   ├── general_appeal.rs
│   ├── emergency_appeal.rs
│   ├── capital_appeal.rs
│   ├── programme_appeal.rs
│   └── matching_appeal.rs
│
├── contributions/
│   ├── mod.rs
│   ├── campaign_donation.rs
│   ├── campaign_pledge.rs
│   ├── contribution_attribution.rs
│   └── campaign_reconciliation.rs
│
├── performance/
│   ├── mod.rs
│   ├── fundraising_progress.rs
│   ├── donor_participation.rs
│   ├── target_achievement.rs
│   ├── fundraising_cost_binding.rs
│   └── fundraising_efficiency.rs
│
└── lifecycle/
    ├── mod.rs
    ├── launch.rs
    ├── suspension.rs
    ├── extension.rs
    ├── closure.rs
    └── surplus_fund_treatment.rs
```

### PART X — GRANT MANAGEMENT

### 22\. Grant subsystem

```text
src/grants/
├── mod.rs
├── grant_registry.rs
├── grant_reference.rs
├── grant_status.rs
├── grant_version.rs
│
├── applications/
│   ├── mod.rs
│   ├── funding_opportunity.rs
│   ├── grant_application.rs
│   ├── proposal.rs
│   ├── application_budget_binding.rs
│   ├── submission.rs
│   ├── evaluation.rs
│   └── award_decision.rs
│
├── agreements/
│   ├── mod.rs
│   ├── grant_agreement.rs
│   ├── grantor_reference.rs
│   ├── grantee_reference.rs
│   ├── award_amount.rs
│   ├── agreement_period.rs
│   ├── eligible_activities.rs
│   ├── eligible_costs.rs
│   ├── prohibited_costs.rs
│   ├── matching_requirements.rs
│   ├── reporting_requirements.rs
│   ├── deliverables.rs
│   └── amendment.rs
│
├── conditions/
│   ├── mod.rs
│   ├── grant_condition.rs
│   ├── performance_condition.rs
│   ├── funding_condition.rs
│   ├── compliance_condition.rs
│   ├── milestone_condition.rs
│   ├── condition_satisfaction.rs
│   └── condition_evidence.rs
│
├── drawdowns/
│   ├── mod.rs
│   ├── drawdown_request.rs
│   ├── drawdown_eligibility.rs
│   ├── drawdown_approval.rs
│   ├── tranche.rs
│   ├── funding_confirmation.rs
│   ├── drawdown_reconciliation.rs
│   └── remaining_award.rs
│
├── expenditure/
│   ├── mod.rs
│   ├── eligible_expenditure.rs
│   ├── expenditure_attribution.rs
│   ├── cost_category.rs
│   ├── indirect_cost_binding.rs
│   ├── shared_cost_binding.rs
│   ├── questioned_cost.rs
│   └── disallowed_cost.rs
│
├── reporting/
│   ├── mod.rs
│   ├── grant_financial_report.rs
│   ├── grant_progress_report.rs
│   ├── expenditure_statement.rs
│   ├── utilisation_report.rs
│   ├── donor_report.rs
│   └── reporting_schedule.rs
│
└── closeout/
    ├── mod.rs
    ├── completion.rs
    ├── final_report.rs
    ├── unspent_funds.rs
    ├── repayment_binding.rs
    ├── asset_disposition_binding.rs
    ├── final_reconciliation.rs
    └── grant_closure.rs
```

### 23\. Grant lifecycle

Funding opportunity

Eligibility and application requirements

Grant application

Proposal, programme and budget

Award and agreement

Conditions, restrictions and reporting obligations

Funding and drawdowns

Authorised requests and confirmed receipts

Programme execution

Eligible expenditure and measurable deliverables

Monitoring and reporting

Financial accountability and impact evidence

Grant closeout

Final reconciliation and residual funds

Grant award, grant income recognition, grant funding received and grant expenditure must remain separate concepts.

### 24\. Grant utilisation illustration

### Illustrative grant monitoring

Grant award (USD)

Funding received (USD)

Eligible expenditure (USD)

Undrawn award

### $25,000.00

Received less expenditure

### $30,000.00

Award utilisation

45.0%

Illustrative only. Received funding less expenditure is not necessarily unrestricted cash or recognised grant income.

### PART XI — GRANT-MAKING AND SUBGRANTS

### 25\. Outgoing grants

```text
src/grantmaking/
├── mod.rs
├── grantmaking_programme.rs
├── funding_call.rs
├── applicant_reference.rs
├── eligibility_policy.rs
├── application_review.rs
├── assessment_criteria.rs
├── selection_decision.rs
├── award_commitment.rs
├── grant_agreement.rs
├── disbursement_binding.rs
├── grantee_monitoring.rs
├── performance_review.rs
├── grant_recovery_binding.rs
└── closeout.rs
```

### 26\. Subrecipient management

```text
src/subgrants/
├── mod.rs
├── subgrant.rs
├── parent_grant_reference.rs
├── subrecipient_reference.rs
├── delegated_funding.rs
├── flow_down_conditions.rs
├── subrecipient_due_diligence.rs
├── subgrant_budget_binding.rs
├── subgrant_expenditure.rs
├── monitoring.rs
├── questioned_costs.rs
├── reporting.rs
└── reconciliation.rs
```

A large international organisation shall be able to manage funding distributed to independent local organisations without automatically acquiring ownership or unrestricted access to their Books.

### PART XII — ENDOWMENTS

### 27\. Endowment management

```text
src/endowments/
├── mod.rs
├── endowment_registry.rs
├── endowment_instrument.rs
├── endowment_purpose.rs
├── endowment_classification.rs
│
├── principal/
│   ├── mod.rs
│   ├── original_principal.rs
│   ├── additional_contribution.rs
│   ├── protected_principal.rs
│   ├── inflation_adjustment_binding.rs
│   └── principal_preservation.rs
│
├── returns/
│   ├── mod.rs
│   ├── investment_income_binding.rs
│   ├── realised_return_binding.rs
│   ├── unrealised_return_binding.rs
│   ├── return_allocation.rs
│   └── return_reconciliation.rs
│
├── spending/
│   ├── mod.rs
│   ├── spending_policy.rs
│   ├── distributable_amount.rs
│   ├── spending_eligibility.rs
│   ├── appropriation.rs
│   ├── underwater_endowment.rs
│   └── expenditure_guard.rs
│
└── lifecycle/
    ├── mod.rs
    ├── establishment.rs
    ├── amendment.rs
    ├── donor_consent.rs
    ├── restriction_release.rs
    └── termination_binding.rs
```

The existing rule that an endowment accepts only investment and appreciation must be replaced with instrument-specific conditions.

Investment owns portfolio management. NPO owns the endowment's charitable purpose, protected principal and spending restrictions.

### PART XIII — PROGRAMMES AND PROJECTS

### 28\. Programme management

```text
src/programmes/
├── mod.rs
├── programme_registry.rs
├── programme_definition.rs
├── programme_objective.rs
├── programme_strategy.rs
├── programme_status.rs
├── programme_geography.rs
│
├── planning/
│   ├── mod.rs
│   ├── needs_assessment.rs
│   ├── theory_of_change.rs
│   ├── programme_design.rs
│   ├── intervention_plan.rs
│   ├── resource_requirements.rs
│   └── programme_budget_binding.rs
│
├── implementation/
│   ├── mod.rs
│   ├── activity.rs
│   ├── intervention.rs
│   ├── milestone.rs
│   ├── deliverable.rs
│   ├── activity_completion.rs
│   └── implementation_evidence.rs
│
└── lifecycle/
    ├── mod.rs
    ├── approval.rs
    ├── activation.rs
    ├── suspension.rs
    ├── extension.rs
    ├── completion.rs
    └── programme_closeout.rs
```

### 29\. Project management

```text
src/projects/
├── mod.rs
├── project_registry.rs
├── project_definition.rs
├── programme_reference.rs
├── project_objective.rs
├── project_scope.rs
├── project_period.rs
├── project_location.rs
├── project_funding.rs
├── project_budget_binding.rs
├── project_cost_binding.rs
├── project_milestone.rs
├── project_deliverable.rs
├── implementation_status.rs
├── completion_evidence.rs
└── project_closeout.rs
```

These modules shall own mission-specific programme and project information, not duplicate a general-purpose project management engine if one exists elsewhere.

### PART XIV — BENEFICIARY MANAGEMENT

### 30\. Beneficiary subsystem

```text
src/beneficiaries/
├── mod.rs
├── beneficiary_registry.rs
├── beneficiary_reference.rs
├── beneficiary_profile.rs
├── household_reference.rs
│
├── eligibility/
│   ├── mod.rs
│   ├── eligibility_policy.rs
│   ├── needs_assessment.rs
│   ├── vulnerability_assessment.rs
│   ├── eligibility_evidence.rs
│   ├── selection_decision.rs
│   └── appeal.rs
│
├── participation/
│   ├── mod.rs
│   ├── enrolment.rs
│   ├── programme_participation.rs
│   ├── assistance_history.rs
│   ├── participation_status.rs
│   ├── exit.rs
│   └── follow_up.rs
│
├── feedback/
│   ├── mod.rs
│   ├── beneficiary_feedback.rs
│   ├── complaint.rs
│   ├── grievance.rs
│   ├── referral.rs
│   └── resolution.rs
│
└── protection/
    ├── mod.rs
    ├── consent_binding.rs
    ├── sensitive_data_binding.rs
    ├── safeguarding_binding.rs
    ├── anonymisation_binding.rs
    ├── disclosure_policy_binding.rs
    └── retention_binding.rs
```

Beneficiaries shall not be required to have Vimbai accounts.

The system must protect vulnerable individuals from unnecessary disclosure, profiling, discrimination and unauthorised tracking.

### PART XV — HUMANITARIAN ASSISTANCE

### 31\. Humanitarian operations

```text
src/humanitarian/
├── mod.rs
├── emergency_response.rs
├── humanitarian_programme.rs
├── response_context.rs
│
├── assessments/
│   ├── mod.rs
│   ├── emergency_needs.rs
│   ├── affected_population.rs
│   ├── assistance_requirements.rs
│   └── assessment_evidence.rs
│
├── assistance/
│   ├── mod.rs
│   ├── assistance_plan.rs
│   ├── food_assistance.rs
│   ├── shelter_assistance.rs
│   ├── medical_assistance.rs
│   ├── education_assistance.rs
│   ├── cash_assistance_binding.rs
│   └── voucher_assistance_binding.rs
│
├── distribution/
│   ├── mod.rs
│   ├── distribution_plan.rs
│   ├── distribution_event.rs
│   ├── beneficiary_entitlement.rs
│   ├── inventory_binding.rs
│   ├── delivery_confirmation.rs
│   ├── duplicate_assistance_detection.rs
│   └── distribution_reconciliation.rs
│
└── monitoring/
    ├── mod.rs
    ├── assistance_coverage.rs
    ├── unmet_needs.rs
    ├── distribution_monitoring.rs
    ├── post_distribution_monitoring.rs
    └── response_outcome.rs
```

Inventory owns physical stock movements. External payment systems own cash transfers. NPO owns the assistance purpose, eligibility, distribution evidence and programme accountability.

### PART XVI — VOLUNTEER MANAGEMENT

### 32\. Volunteers

```text
src/volunteers/
├── mod.rs
├── volunteer_registry.rs
├── volunteer_reference.rs
├── volunteer_profile.rs
├── volunteer_skills.rs
├── availability.rs
│
├── engagement/
│   ├── mod.rs
│   ├── registration.rs
│   ├── onboarding.rs
│   ├── assignment.rs
│   ├── training_reference.rs
│   ├── supervision.rs
│   └── completion.rs
│
├── contributions/
│   ├── mod.rs
│   ├── volunteer_hours.rs
│   ├── donated_service.rs
│   ├── professional_service.rs
│   ├── contribution_evidence.rs
│   ├── valuation_binding.rs
│   └── recognition_binding.rs
│
└── welfare/
    ├── mod.rs
    ├── expense_reimbursement_binding.rs
    ├── safeguarding_binding.rs
    ├── incident_binding.rs
    ├── insurance_binding.rs
    └── volunteer_feedback.rs
```

Volunteer contributions must remain distinguishable from employment and payroll obligations.

### PART XVII — MEMBERSHIP AND COMMUNITY PARTICIPATION

### 33\. Non-profit membership

```text
src/membership/
├── mod.rs
├── association_member_reference.rs
├── membership_category.rs
├── membership_application.rs
├── membership_eligibility.rs
├── membership_status.rs
├── membership_period.rs
├── membership_dues_binding.rs
├── participation_rights.rs
├── voting_eligibility.rs
├── membership_renewal.rs
├── membership_suspension.rs
└── membership_termination.rs
```

Association membership is a business-domain concept. It is not the same as Vimbai user membership, Book access or security permissions.

Invoicing shall own applicable membership billing.

### PART XVIII — BUDGETS AND PROGRAMME COSTS

### 34\. NPO budget integration

```text
src/budgeting/
├── mod.rs
├── npo_budget_context.rs
├── fund_budget_binding.rs
├── grant_budget_binding.rs
├── programme_budget_binding.rs
├── project_budget_binding.rs
├── donor_budget_binding.rs
├── restricted_budget_binding.rs
├── expenditure_eligibility.rs
├── budget_amendment_binding.rs
├── budget_variance_binding.rs
└── donor_budget_reconciliation.rs
```

The existing NPO budget operations shall delegate authoritative budgeting to the Budgeting crate.

### 35\. Functional expenditure classification

```text
src/functional_expenses/
├── mod.rs
├── functional_category.rs
├── programme_services.rs
├── management_and_general.rs
├── fundraising_expenses.rs
├── shared_expenditure.rs
├── direct_cost_binding.rs
├── indirect_cost_binding.rs
├── allocation_basis_binding.rs
├── donor_cost_eligibility.rs
├── allocation_evidence.rs
└── functional_reconciliation.rs
```

Costing shall calculate and allocate costs. NPO supplies the mission-specific functional classifications and donor eligibility requirements.

### PART XIX — NON-PROFIT GOVERNANCE

### 36\. Governance subsystem

```text
src/governance/
├── mod.rs
├── governance_profile.rs
├── governing_instrument.rs
├── charitable_objectives.rs
│
├── governing_body/
│   ├── mod.rs
│   ├── trustee_reference.rs
│   ├── board_member_reference.rs
│   ├── appointment_reference.rs
│   ├── term_reference.rs
│   └── fiduciary_obligation.rs
│
├── decisions/
│   ├── mod.rs
│   ├── meeting_reference.rs
│   ├── resolution_reference.rs
│   ├── voting_evidence.rs
│   ├── approval_evidence.rs
│   └── decision_history.rs
│
├── accountability/
│   ├── mod.rs
│   ├── conflict_of_interest.rs
│   ├── related_party_binding.rs
│   ├── private_benefit_restriction.rs
│   ├── mission_compliance.rs
│   ├── stewardship_obligation.rs
│   └── governance_disclosure.rs
│
└── continuity/
    ├── mod.rs
    ├── governing_instrument_amendment.rs
    ├── charitable_purpose_change.rs
    ├── asset_lock_binding.rs
    ├── dissolution_plan.rs
    └── residual_asset_transfer_binding.rs
```

General board management and corporate governance must remain with their authoritative components.

NPO owns the charitable-purpose, stewardship and non-distribution obligations specific to non-profit organisations.

### PART XX — MONITORING, EVALUATION AND LEARNING

### 37\. Impact measurement

```text
src/impact/
├── mod.rs
├── impact_framework.rs
├── impact_objective.rs
├── impact_assessment.rs
├── assessment_version.rs
│
├── indicators/
│   ├── mod.rs
│   ├── indicator_definition.rs
│   ├── quantitative_indicator.rs
│   ├── qualitative_indicator.rs
│   ├── baseline.rs
│   ├── target.rs
│   ├── measurement.rs
│   ├── measurement_period.rs
│   └── indicator_validation.rs
│
├── results/
│   ├── mod.rs
│   ├── inputs.rs
│   ├── activities.rs
│   ├── outputs.rs
│   ├── outcomes.rs
│   ├── long_term_impact.rs
│   └── unintended_outcomes.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── evaluation_plan.rs
│   ├── evaluation_method.rs
│   ├── attribution.rs
│   ├── contribution_analysis.rs
│   ├── counterfactual_binding.rs
│   ├── evidence_quality.rs
│   └── evaluation_result.rs
│
└── learning/
    ├── mod.rs
    ├── lessons_learned.rs
    ├── recommendations.rs
    ├── corrective_action.rs
    ├── programme_adaptation.rs
    └── learning_history.rs
```

### 38\. Results chain

Inputs

Funding, people, equipment and time

Activities

Services and interventions delivered

Outputs

Direct measurable results

Outcomes

Changes experienced by beneficiaries

Impact

Long-term social or environmental change

Financial expenditure alone must not be treated as evidence of social impact.

### 39\. Social Return on Investment

The existing `analyse_sroi()` shall evolve beyond a simple social-value-to-investment ratio.

```text
src/impact/sroi/
├── mod.rs
├── sroi_assessment.rs
├── stakeholder_scope.rs
├── investment_binding.rs
├── outcome_valuation.rs
├── financial_proxy.rs
├── deadweight.rs
├── attribution.rs
├── displacement.rs
├── drop_off.rs
├── impact_duration.rs
├── discounting_binding.rs
├── present_value_binding.rs
├── sensitivity_binding.rs
├── uncertainty.rs
├── sroi_result.rs
└── methodology_snapshot.rs
```

### Illustrative adjusted SROI

Investment (USD)

Estimated social value (USD)

Deadweight

20%

Attribution to other contributors

15%

Illustrative social return per $1 invested

### 2.38 : 1

This simplified example excludes displacement, drop-off, discounting and other adjustments. Social value is an estimate, not accounting profit.

Finance and authoritative calculation components shall provide general financial mathematics. NPO owns the social-impact methodology and evidence.

### PART XXI — SUSTAINABLE DEVELOPMENT AND DONOR FRAMEWORKS

### 40\. Framework interoperability

```text
src/frameworks/
├── mod.rs
├── framework_registry.rs
├── framework_version.rs
├── indicator_mapping.rs
│
├── sdg/
│   ├── mod.rs
│   ├── goal_reference.rs
│   ├── target_reference.rs
│   ├── indicator_reference.rs
│   └── contribution_mapping.rs
│
├── humanitarian/
│   ├── mod.rs
│   ├── humanitarian_indicator.rs
│   ├── response_framework.rs
│   └── accountability_mapping.rs
│
├── donor/
│   ├── mod.rs
│   ├── donor_framework.rs
│   ├── donor_indicator.rs
│   ├── donor_template.rs
│   └── reporting_mapping.rs
│
└── custom/
    ├── mod.rs
    ├── custom_framework.rs
    ├── custom_indicator.rs
    └── framework_validation.rs
```

The system shall support configurable mappings to frameworks such as the UN Sustainable Development Goals, donor results frameworks, humanitarian accountability frameworks and organisation-specific impact models.

No framework shall be universally mandatory.

### PART XXII — RECEIPTS AND DONOR ACKNOWLEDGEMENTS

### 41\. Donation receipts

The existing receipt numbering, verification and PDF generation functionality shall be separated into NPO-specific receipt semantics and general document infrastructure.

```text
src/receipts/
├── mod.rs
├── donation_receipt.rs
├── receipt_reference.rs
├── receipt_number_binding.rs
├── receipt_eligibility.rs
├── donor_acknowledgement.rs
├── tax_deductibility_binding.rs
├── receipt_issuance.rs
├── receipt_correction.rs
├── receipt_cancellation.rs
├── receipt_verification_binding.rs
├── authenticity_evidence.rs
├── document_rendering_binding.rs
└── delivery_binding.rs
```

A donation receipt must not automatically certify that a contribution is tax-deductible.

Tax deductibility shall depend on authoritative regulatory and taxation evidence.

### PART XXIII — ACCOUNTING INTEGRATION

### 42\. NPO accounting contracts

```text
src/accounting/
├── mod.rs
├── accounting_context.rs
├── fund_dimension_binding.rs
├── programme_dimension_binding.rs
├── grant_dimension_binding.rs
├── donor_dimension_binding.rs
│
├── facts/
│   ├── mod.rs
│   ├── contribution_fact.rs
│   ├── grant_award_fact.rs
│   ├── grant_receipt_fact.rs
│   ├── conditional_funding_fact.rs
│   ├── pledge_fact.rs
│   ├── in_kind_contribution_fact.rs
│   ├── fund_expenditure_fact.rs
│   ├── restriction_release_fact.rs
│   ├── endowment_return_fact.rs
│   ├── outgoing_grant_fact.rs
│   └── grant_refund_fact.rs
│
├── recognition/
│   ├── mod.rs
│   ├── recognition_request.rs
│   ├── recognition_status.rs
│   ├── accounting_reference.rs
│   ├── committed_outcome.rs
│   ├── uncertain_outcome.rs
│   └── reversal_binding.rs
│
└── reconciliation/
    ├── mod.rs
    ├── fund_reconciliation.rs
    ├── grant_reconciliation.rs
    ├── donation_reconciliation.rs
    ├── restriction_reconciliation.rs
    ├── endowment_reconciliation.rs
    └── reconciliation_evidence.rs
```

No journal posting engine shall exist inside NPO.

### 43\. Accounting standards

The NPO crate shall support the necessary domain facts and disclosures for applicable frameworks, including:

| Framework                      | Applicability                                   |
| ------------------------------ | ----------------------------------------------- |
| IFRS                           | Where applicable to the reporting entity        |
| IFRS for SMEs                  | Eligible entities under applicable requirements |
| IPSAS                          | Applicable public-sector reporting entities     |
| US GAAP ASC 958                | Applicable US not-for-profit entities           |
| Charities SORP                 | Applicable UK and Irish charity reporting       |
| National accounting frameworks | Jurisdiction-specific requirements              |
| Cash-basis reporting           | Where permitted                                 |
| Donor-specific reporting       | Contractual funding accountability              |

Accounting shall own recognition, measurement, presentation and accounting policy decisions.

NPO shall supply the specialised non-profit information required by those decisions.

### PART XXIV — CONTINUOUS FINANCIAL REPORTING

### 44\. NPO reporting integration

```text
src/reporting/
├── mod.rs
├── reporting_context.rs
├── reporting_period.rs
├── reporting_snapshot.rs
│
├── financial/
│   ├── mod.rs
│   ├── statement_of_activities_binding.rs
│   ├── statement_of_position_binding.rs
│   ├── cash_flow_binding.rs
│   ├── net_assets_binding.rs
│   ├── functional_expenses_binding.rs
│   └── financial_disclosure_binding.rs
│
├── funds/
│   ├── mod.rs
│   ├── fund_register.rs
│   ├── fund_movement_report.rs
│   ├── fund_balance_report.rs
│   ├── restriction_report.rs
│   ├── restriction_release_report.rs
│   └── endowment_report.rs
│
├── donors/
│   ├── mod.rs
│   ├── donor_contribution_report.rs
│   ├── donation_register.rs
│   ├── pledge_report.rs
│   ├── donor_stewardship_report.rs
│   └── fundraising_report.rs
│
├── grants/
│   ├── mod.rs
│   ├── grant_register.rs
│   ├── grant_utilisation_report.rs
│   ├── grant_expenditure_report.rs
│   ├── grant_compliance_report.rs
│   └── grant_closeout_report.rs
│
├── programmes/
│   ├── mod.rs
│   ├── programme_performance.rs
│   ├── project_progress.rs
│   ├── beneficiary_coverage.rs
│   ├── volunteer_report.rs
│   └── impact_report.rs
│
└── disclosures/
    ├── mod.rs
    ├── donor_restrictions.rs
    ├── endowment_disclosures.rs
    ├── grant_commitments.rs
    ├── conditional_contributions.rs
    ├── donated_services.rs
    ├── related_party_binding.rs
    └── liquidity_disclosure_binding.rs
```

Users must be able to access reports at any minute, hour, day or year without waiting for routine financial period closure.

### 45\. Continuous processing workflow

Donation, grant or expenditure entered

NPO validates the purpose and applicable restrictions

Application orchestration

Coordinates the authorised business operation

Accounting recognition

Applies the applicable financial treatment

Ledger Core commit

Preserves the authoritative financial transaction

NPO reconciliation

Updates the committed fund and grant accountability views

Continuous reports

Users access current committed information

Reports must distinguish committed financial state from pending, provisional and unreconciled operations.

### PART XXV — MULTI-ENTITY AND FEDERATED ORGANISATIONS

### 46\. International NPO operations

```text
src/federation/
├── mod.rs
├── federation_reference.rs
├── chapter_reference.rs
├── affiliate_reference.rs
├── regional_office_reference.rs
├── federation_agreement.rs
├── delegated_authority.rs
├── shared_programme.rs
├── cross_border_grant.rs
├── inter_entity_funding_binding.rs
├── local_reporting_requirements.rs
├── federation_reporting_scope.rs
├── consolidation_binding.rs
├── elimination_binding.rs
└── federation_reconciliation.rs
```

International foundation or federation

Authorised coordination and shared mission

Africa

Regional entities

Europe

Regional entities

Asia

Regional entities

Americas

Regional entities

Independent Books

Local regulatory policies

Restricted funding agreements

Authorised consolidated reports

Independent failure boundaries

Cross-border programme coordination

Consolidation must respect legal ownership, control relationships, accounting requirements and data sovereignty.

A federation relationship does not automatically permit access to every affiliated organisation's financial records.

### PART XXVI — COMPLIANCE, AUDIT AND SAFEGUARDING

### 47\. NPO compliance integration

```text
src/compliance/
├── mod.rs
├── compliance_context.rs
├── charitable_registration_binding.rs
├── regulatory_filing_binding.rs
├── fundraising_authorisation_binding.rs
├── grant_compliance_binding.rs
├── donor_due_diligence_binding.rs
├── cross_border_funding_binding.rs
├── sanctions_screening_binding.rs
├── tax_exemption_binding.rs
├── reporting_obligation.rs
├── compliance_calendar_binding.rs
└── compliance_evidence.rs
```

### 48\. Audit integration

```text
src/audit/
├── mod.rs
├── audit_context.rs
├── donation_evidence.rs
├── fund_evidence.rs
├── restriction_evidence.rs
├── grant_evidence.rs
├── expenditure_evidence.rs
├── beneficiary_evidence.rs
├── programme_evidence.rs
├── impact_evidence.rs
├── governance_evidence.rs
├── internal_control_binding.rs
├── audit_finding_binding.rs
└── corrective_action_binding.rs
```

The existing internal control and audit report functions shall become integrations with authoritative Audit, Compliance and Security capabilities.

NPO must not issue its own independent audit opinion.

### 49\. Safeguarding

```text
src/safeguarding/
├── mod.rs
├── safeguarding_policy_binding.rs
├── protection_requirement.rs
├── beneficiary_protection.rs
├── volunteer_protection.rs
├── child_protection_binding.rs
├── vulnerable_person_protection.rs
├── confidential_complaint.rs
├── incident_reference.rs
├── referral_binding.rs
├── response_tracking.rs
└── restricted_disclosure.rs
```

Sensitive safeguarding records must have stricter access controls than ordinary programme information.

### PART XXVII — SECURITY AND PRIVACY

### 50\. Security integration

```text
src/security/
├── mod.rs
├── actor_context_binding.rs
├── organisation_scope_binding.rs
├── book_scope_binding.rs
├── permission_binding.rs
├── approval_binding.rs
├── donor_access_binding.rs
├── beneficiary_access_binding.rs
├── fund_access_binding.rs
├── grant_access_binding.rs
├── segregation_of_duties.rs
├── restricted_expenditure_guard.rs
├── confidential_reporting_guard.rs
├── export_authorisation.rs
└── security_evidence.rs
```

### 51\. Fraud and misuse evidence

```text
src/fraud_evidence/
├── mod.rs
├── duplicate_donation_signal.rs
├── duplicate_beneficiary_signal.rs
├── duplicate_grant_claim_signal.rs
├── duplicate_receipt_signal.rs
├── restricted_fund_misuse_signal.rs
├── unsupported_expenditure_signal.rs
├── grant_overclaim_signal.rs
├── conflicting_allocation_signal.rs
├── altered_impact_evidence_signal.rs
├── related_party_signal.rs
├── risk_escalation_binding.rs
└── incident_binding.rs
```

NPO shall produce relevant domain evidence. Risk and Security shall determine authoritative risk and enforcement decisions.

### PART XXVIII — OFFLINE-FIRST OPERATIONS

### 52\. Offline subsystem

```text
src/offline/
├── mod.rs
├── offline_context.rs
├── local_donation_recording.rs
├── local_beneficiary_registration.rs
├── local_programme_activity.rs
├── local_distribution_record.rs
├── local_volunteer_record.rs
├── local_impact_measurement.rs
├── cached_restriction_policy.rs
├── offline_fund_authority.rs
├── provisional_receipt.rs
├── deferred_accounting_binding.rs
├── deferred_reporting.rs
├── synchronisation_binding.rs
└── reconciliation.rs
```

| Operation                            | Offline support                         |
| ------------------------------------ | --------------------------------------- |
| Record donations                     | Yes, with appropriate evidence          |
| Register beneficiaries               | Yes, subject to privacy policies        |
| Record programme activities          | Yes                                     |
| Record volunteer hours               | Yes                                     |
| Record humanitarian distributions    | Yes, within authorised allocations      |
| Prepare grant reports                | Yes, using available data               |
| Spend restricted resources           | Only within valid local authority       |
| Confirm external bank transfers      | Requires authoritative evidence         |
| Submit regulatory reports            | Deferred where connectivity is required |
| Synchronise with other organisations | Upon permitted connectivity             |

The system shall support remote villages, disaster zones, refugee assistance programmes and other environments with unreliable connectivity.

### PART XXIX — DISTRIBUTED OPERATIONS AND CONCURRENCY

### 53\. Distributed domain contracts

```text
src/distributed/
├── mod.rs
├── authority_scope.rs
├── distributed_fund_reference.rs
├── distributed_grant_reference.rs
├── branch_allocation.rs
├── delegated_fund_authority.rs
├── allocation_reservation.rs
├── offline_expenditure_authority.rs
├── duplicate_donation_detection.rs
├── duplicate_distribution_detection.rs
├── cross_entity_reconciliation.rs
├── partition_context.rs
├── conflicting_restrictions.rs
├── authority_transfer.rs
└── federation_binding.rs
```

NPO shall not implement a distributed database, consensus algorithm, task scheduler or synchronisation engine.

### 54\. Concurrency invariants

```text
src/concurrency/
├── mod.rs
├── operation_identity.rs
├── expected_version.rs
├── fund_allocation_guard.rs
├── fund_expenditure_guard.rs
├── donation_identity_guard.rs
├── grant_drawdown_guard.rs
├── pledge_fulfilment_guard.rs
├── receipt_number_guard.rs
├── restriction_change_guard.rs
├── beneficiary_distribution_guard.rs
├── endowment_spending_guard.rs
├── conflict_classification.rs
└── reconciliation_binding.rs
```

| Concurrent operation             | Required guarantee                   |
| -------------------------------- | ------------------------------------ |
| Multiple donations               | No lost contributions                |
| Multiple fund expenditures       | No unauthorised overspending         |
| Multiple grant drawdowns         | No excessive drawdown                |
| Simultaneous restriction changes | Version-consistent outcomes          |
| Repeated pledge processing       | No duplicate donation effects        |
| Multiple receipt issuances       | No conflicting receipt numbers       |
| Simultaneous distributions       | No unauthorised duplicate assistance |
| Independent organisations        | Failure and data isolation           |

Runtime and database adapters shall enforce the execution and transaction guarantees required by these domain invariants.

### PART XXX — RESILIENCE AND RECOVERY

### 55\. Recovery subsystem

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── interrupted_donation.rs
├── interrupted_fund_allocation.rs
├── interrupted_grant_drawdown.rs
├── interrupted_pledge_processing.rs
├── interrupted_receipt_issuance.rs
├── interrupted_distribution.rs
├── interrupted_restriction_release.rs
├── uncertain_accounting_outcome.rs
├── duplicate_operation_detection.rs
├── reconciliation_plan.rs
├── recovery_verification.rs
└── recovery_evidence.rs
```

### 55.1 Required failure handling

| Failure                                         | Required response                              |
| ----------------------------------------------- | ---------------------------------------------- |
| Power outage during donation recording          | Recover committed state or safely resume       |
| Network outage during humanitarian distribution | Preserve valid local records                   |
| Accounting timeout                              | Preserve uncertain outcome and reconcile       |
| Duplicate request                               | Prevent duplicate financial effects            |
| Interrupted grant drawdown                      | Reconcile before retry                         |
| Storage exhaustion                              | Prevent unsupported success responses          |
| Invalid restriction policy                      | Prevent unauthorised expenditure               |
| Corrupted programme evidence                    | Quarantine and investigate                     |
| Failure in another organisation                 | Contain the affected fault domain              |
| Failed software upgrade                         | Preserve historical records and recover safely |

### 56\. Fundamental guarantees

The NPO crate shall preserve:

| Guarantee       | NPO interpretation                                            |
| --------------- | ------------------------------------------------------------- |
| Atomicity       | Domain transitions remain consistent                          |
| Consistency     | Funds, grants and allocations reconcile                       |
| Isolation       | No unauthorised cross-organisation access                     |
| Durability      | Committed records survive interruptions                       |
| Immutability    | Historical evidence remains preserved                         |
| Determinism     | Equivalent inputs reproduce equivalent calculations           |
| Idempotency     | Retries do not duplicate contributions or expenditure         |
| Traceability    | Resources remain traceable to their purpose                   |
| Recoverability  | Interrupted operations reconcile safely                       |
| Accountability  | Donor conditions remain demonstrably satisfied                |
| Confidentiality | Sensitive donor and beneficiary information remains protected |

These guarantees must be verified end to end with the underlying authoritative components.

### PART XXXI — POLICY AND CONFIGURATION

### 57\. Configurable NPO policies

```text
src/policies/
├── mod.rs
├── npo_policy.rs
├── policy_registry.rs
├── policy_version.rs
├── policy_resolution.rs
├── policy_validation.rs
│
├── funds/
│   ├── mod.rs
│   ├── fund_classification_policy.rs
│   ├── fund_availability_policy.rs
│   ├── fund_transfer_policy.rs
│   └── fund_closure_policy.rs
│
├── contributions/
│   ├── mod.rs
│   ├── gift_acceptance_policy.rs
│   ├── anonymous_donation_policy.rs
│   ├── restricted_gift_policy.rs
│   └── pledge_policy.rs
│
├── grants/
│   ├── mod.rs
│   ├── grant_acceptance_policy.rs
│   ├── eligible_cost_policy.rs
│   ├── drawdown_policy.rs
│   └── closeout_policy.rs
│
├── programmes/
│   ├── mod.rs
│   ├── beneficiary_eligibility_policy.rs
│   ├── distribution_policy.rs
│   ├── volunteer_policy.rs
│   └── impact_measurement_policy.rs
│
└── governance/
    ├── mod.rs
    ├── stewardship_policy.rs
    ├── endowment_spending_policy.rs
    ├── charitable_asset_policy.rs
    └── approval_policy_binding.rs
```

No fixed revenue threshold shall determine whether an organisation can use essential NPO functionality.

No arbitrary hardcoded monetary approval limits shall be embedded in the domain.

### PART XXXII — NON-PROFIT OPERATIONAL INTELLIGENCE

### 58\. Domain signals

```text
src/signals/
├── mod.rs
├── fund_depletion_signal.rs
├── grant_expiry_signal.rs
├── unspent_grant_signal.rs
├── grant_reporting_signal.rs
├── pledge_fulfilment_signal.rs
├── donor_concentration_signal.rs
├── funding_gap_signal.rs
├── programme_delay_signal.rs
├── beneficiary_coverage_signal.rs
├── impact_target_signal.rs
├── restriction_violation_signal.rs
├── endowment_preservation_signal.rs
└── intelligence_binding.rs
```

These signals shall allow Vimbai Intelligence to help organisations identify operational problems without duplicating its intelligence engine.

Examples include:

* A grant approaching expiry with significant unspent resources.

* A programme with insufficient eligible funding.

* Restricted funds being allocated to an incompatible activity.

* A donor report approaching its contractual deadline.

* An endowment distribution threatening protected principal.

* A programme spending resources without corresponding outcome evidence.

### PART XXXIII — EVENTS AND QUERIES

### 59\. Domain events

```text
src/events/
├── mod.rs
├── npo_event.rs
├── fund_created.rs
├── fund_allocated.rs
├── fund_restricted.rs
├── restriction_released.rs
├── donation_recorded.rs
├── donation_accepted.rs
├── pledge_created.rs
├── pledge_fulfilled.rs
├── grant_awarded.rs
├── grant_drawdown_recorded.rs
├── grant_condition_satisfied.rs
├── grant_closed.rs
├── programme_started.rs
├── programme_completed.rs
├── beneficiary_enrolled.rs
├── assistance_distributed.rs
├── volunteer_contribution_recorded.rs
├── impact_measured.rs
├── endowment_appropriated.rs
└── publication_binding.rs
```

The existing platform event infrastructure shall remain authoritative for event transport and delivery.

### 60\. Query subsystem

```text
src/queries/
├── mod.rs
├── fund_lookup.rs
├── donor_lookup.rs
├── donation_lookup.rs
├── grant_lookup.rs
├── programme_lookup.rs
├── project_lookup.rs
├── beneficiary_lookup.rs
├── volunteer_lookup.rs
├── restricted_resources.rs
├── available_resources.rs
├── outstanding_pledges.rs
├── active_grants.rs
├── grant_obligations.rs
├── programme_outcomes.rs
├── historical_snapshot.rs
├── pagination_binding.rs
└── streaming_query.rs
```

The existing fixed 2,000-record query behaviour in `npo_scale.rs` must be retired.

Queries must support indexed retrieval, stable pagination, streaming, historical snapshots and authorised scope filtering.

### PART XXXIV — IMPORT, EXPORT AND MIGRATION

### 61\. Import subsystem

```text
src/import/
├── mod.rs
├── import_request.rs
├── source_mapping.rs
├── fund_mapping.rs
├── donor_mapping.rs
├── donation_mapping.rs
├── grant_mapping.rs
├── pledge_mapping.rs
├── programme_mapping.rs
├── beneficiary_mapping.rs
├── volunteer_mapping.rs
├── impact_mapping.rs
├── document_extraction_binding.rs
├── duplicate_detection.rs
├── import_preview.rs
├── import_validation.rs
└── import_reconciliation.rs
```

Multimodal shall extract information from paper records, receipts, grant agreements, spreadsheets and other documents.

NPO shall interpret and validate the extracted domain information.

### 62\. Export subsystem

```text
src/export/
├── mod.rs
├── export_request.rs
├── export_scope.rs
├── fund_export.rs
├── donor_export.rs
├── donation_export.rs
├── grant_export.rs
├── programme_export.rs
├── impact_export.rs
├── donor_report_export.rs
├── regulatory_export_binding.rs
├── redaction_binding.rs
└── export_receipt.rs
```

### 63\. Existing implementation migration

```text
src/migration/
├── mod.rs
├── legacy_fund.rs
├── legacy_fund_transaction.rs
├── legacy_restriction.rs
├── legacy_donor.rs
├── legacy_scale_donor.rs
├── legacy_donation.rs
├── legacy_scale_donation.rs
├── legacy_grant.rs
├── legacy_drawdown.rs
├── legacy_pledge.rs
├── legacy_programme.rs
├── legacy_project.rs
├── legacy_budget_binding.rs
├── legacy_organisation_binding.rs
├── legacy_equity_transfer.rs
├── legacy_creditor_transfer.rs
├── legacy_feature_policy.rs
├── legacy_receipt.rs
├── financial_reconciliation.rs
├── migration_validation.rs
└── migration_receipt.rs
```

### 63.1 Migration mapping

| Existing function or component | Target                                      |
| ------------------------------ | ------------------------------------------- |
| create_npo_fund()              | funds/lifecycle/creation.rs                 |
| record_fund_transaction()      | funds/movements/ and Accounting integration |
| restrict_fund()                | restrictions/                               |
| net_assets_of()                | Authoritative Accounting integration        |
| create_donation()              | donations/                                  |
| record_donation()              | Same authoritative donation subsystem       |
| create_donor()                 | donors/                                     |
| create_grant()                 | grants/                                     |
| record_drawdown()              | grants/drawdowns/                           |
| create_pledge()                | pledges/                                    |
| run_pledges()                  | Pledges and Runtime scheduling              |
| create_project()               | projects/                                   |
| create_program()               | programmes/                                 |
| create_npo_budget()            | Budgeting integration                       |
| analyse_sroi()                 | impact/sroi/                                |
| describe_asset()               | Assets integration                          |
| receipt_pdf()                  | Documents rendering binding                 |
| declare_dividend()             | Equity                                      |
| add_shareholder()              | Equity                                      |
| partner_draw()                 | Equity and Accounting                       |
| report_creditors()             | Accounting                                  |
| org_features()                 | Monetization and capability policy          |
| org_book()                     | Existing Book authority                     |
| report_consolidated()          | Accounting consolidation integration        |

Existing records must be preserved and reconciled before retiring the legacy implementations.

### PART XXXV — SCALABILITY AND RESOURCE MANAGEMENT

### 64\. Workload contracts

```text
src/workloads/
├── mod.rs
├── workload_descriptor.rs
├── bulk_donation_import.rs
├── bulk_donor_import.rs
├── bulk_beneficiary_import.rs
├── recurring_pledge_workload.rs
├── grant_reporting_workload.rs
├── fund_reconciliation_workload.rs
├── humanitarian_distribution_workload.rs
├── impact_aggregation_workload.rs
├── federation_reporting_workload.rs
├── streaming_contract.rs
├── partitioning_contract.rs
├── cancellation_contract.rs
└── resource_requirements.rs
```

### Deployment scale

Individual volunteer

Offline donations and programme records

Community organisation

Local funds, beneficiaries and volunteers

National NGO

Multiple branches, grants and programmes

International NGO

Cross-border funding and humanitarian operations

Global federation

Independent organisations and distributed accountability

There shall be no arbitrary architectural limits on the number of funds, donors, donations, beneficiaries, grants, programmes, branches or participating organisations.

Actual workloads must respect configurable resource budgets, privacy restrictions and verified storage capabilities.

### PART XXXVI — MACHINE-READABLE CONTRACTS

### 65\. Contract directory

```text
npo/contracts/
├── npo-profile.schema.json
├── fund.schema.json
├── fund-restriction.schema.json
├── fund-allocation.schema.json
├── fund-position.schema.json
├── donor.schema.json
├── donation.schema.json
├── in-kind-contribution.schema.json
├── pledge.schema.json
├── fundraising-campaign.schema.json
├── grant.schema.json
├── grant-agreement.schema.json
├── grant-condition.schema.json
├── grant-drawdown.schema.json
├── grant-expenditure.schema.json
├── subgrant.schema.json
├── endowment.schema.json
├── endowment-spending-policy.schema.json
├── programme.schema.json
├── project.schema.json
├── beneficiary.schema.json
├── assistance-distribution.schema.json
├── volunteer.schema.json
├── volunteer-contribution.schema.json
├── impact-indicator.schema.json
├── impact-measurement.schema.json
├── sroi-assessment.schema.json
├── donation-receipt.schema.json
├── governance-evidence.schema.json
├── accounting-binding.schema.json
├── reconciliation-result.schema.json
├── operation-outcome.schema.json
└── npo-event.schema.json
```

Contracts shall specify scope, validation, versioning, exact monetary representation, privacy requirements, evidence, compatibility and failure semantics.

### PART XXXVII — TESTING AND VERIFICATION

### 66\. Test structure

```text
npo/tests/
├── conformance/
├── integration/
├── funds/
├── restrictions/
├── donations/
├── donors/
├── pledges/
├── fundraising/
├── grants/
├── grantmaking/
├── subgrants/
├── endowments/
├── programmes/
├── projects/
├── beneficiaries/
├── humanitarian/
├── volunteers/
├── membership/
├── governance/
├── impact/
├── receipts/
├── accounting/
├── reporting/
├── federation/
├── compliance/
├── security/
├── privacy/
├── concurrency/
├── distributed/
├── offline/
├── recovery/
├── fault_injection/
├── property/
├── migration/
├── compatibility/
└── scale/
```

### 67\. Benchmarks

```text
npo/benches/
├── fund_lookup.rs
├── fund_reconciliation.rs
├── restriction_evaluation.rs
├── donation_recording.rs
├── donor_lookup.rs
├── grant_drawdown.rs
├── pledge_processing.rs
├── beneficiary_lookup.rs
├── bulk_distribution.rs
├── impact_aggregation.rs
├── grant_reporting.rs
├── concurrent_allocation.rs
├── federation_reporting.rs
└── bulk_import.rs
```

### 68\. Mandatory production acceptance criteria

| Scenario                                  | Required outcome                                  |
| ----------------------------------------- | ------------------------------------------------- |
| Duplicate fund code                       | Refused within applicable scope                   |
| Caller-supplied financial balance         | Not accepted as authoritative                     |
| Unauthorised restricted expenditure       | Prevented                                         |
| Valid endowment contribution              | Accepted according to instrument conditions       |
| Excessive endowment spending              | Prevented                                         |
| Duplicate donation                        | No duplicate financial effect                     |
| Unfulfilled pledge                        | Not represented as received cash                  |
| Conditional grant                         | Conditions and recognition remain distinguishable |
| Excessive grant drawdown                  | Prevented                                         |
| Grant expenditure outside permitted scope | Rejected or formally escalated                    |
| Duplicate beneficiary distribution        | Detected and reconciled                           |
| Concurrent fund expenditure               | No unauthorised overspending                      |
| Unknown accounting outcome                | Explicit pending or uncertain status              |
| Statement of financial position           | Includes authoritative liabilities                |
| Asset depreciation                        | Uses authoritative asset information              |
| Historical impact assessment              | Reproducible                                      |
| Invalid SROI denominator                  | Explicit failure                                  |
| Donor anonymity                           | Preserved                                         |
| Unauthorised beneficiary access           | Rejected                                          |
| Offline power loss                        | Committed records recoverable                     |
| Distributed partition                     | Valid authority preserved                         |
| Large datasets                            | No silent fixed-record truncation                 |
| Historical migration                      | No unexplained financial changes                  |
| General company operations                | Delegated to appropriate owners                   |
| Ledger integration                        | No competing ledger                               |
| Safe Rust                                 | No unsafe code                                    |

### PART XXXVIII — DOCUMENTATION AND GOVERNANCE

### 69\. Documentation directory

```text
npo/docs/
├── architecture/
│   ├── overview.md
│   ├── domain-boundaries.md
│   ├── fund-model.md
│   ├── restriction-model.md
│   ├── donation-model.md
│   ├── grant-model.md
│   ├── endowment-model.md
│   ├── programme-model.md
│   ├── beneficiary-model.md
│   ├── impact-model.md
│   ├── accounting-integration.md
│   ├── security-model.md
│   ├── concurrency-model.md
│   ├── offline-model.md
│   └── federation-model.md
├── subsystems/
├── contracts/
├── files/
├── policies/
├── standards/
├── migration/
├── operations/
└── verification/
```

### 70\. Independent file design contracts

Every implementation file shall have an independently verifiable design contract containing:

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
DOMAIN_INVARIANTS
MONETARY_INVARIANTS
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

The exact format shall be reconciled with Vimbai's applicable repository governance documents.

### PART XXXIX — CONSOLIDATED TARGET STRUCTURE

### 71\. Complete crate overview

```text
rust/crates/domains/npo/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── NPO-DESIGN.md
├── CHANGELOG.md
├── contracts/
├── policies/
├── standards/
├── profiles/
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
│   ├── organisation/
│   ├── funds/
│   ├── restrictions/
│   ├── donations/
│   ├── in_kind/
│   ├── donors/
│   ├── pledges/
│   ├── fundraising/
│   ├── grants/
│   ├── grantmaking/
│   ├── subgrants/
│   ├── endowments/
│   ├── programmes/
│   ├── projects/
│   ├── beneficiaries/
│   ├── humanitarian/
│   ├── volunteers/
│   ├── membership/
│   ├── budgeting/
│   ├── functional_expenses/
│   ├── governance/
│   ├── impact/
│   ├── frameworks/
│   ├── receipts/
│   ├── accounting/
│   ├── reporting/
│   ├── federation/
│   ├── compliance/
│   ├── audit/
│   ├── safeguarding/
│   ├── security/
│   ├── fraud_evidence/
│   ├── offline/
│   ├── distributed/
│   ├── concurrency/
│   ├── recovery/
│   ├── policies/
│   ├── signals/
│   ├── events/
│   ├── queries/
│   ├── import/
│   ├── export/
│   ├── migration/
│   ├── compatibility/
│   └── workloads/
│
├── tests/
├── benches/
└── examples/
```

Each subsystem shall have a single authoritative implementation. Integration directories shall contain bindings rather than duplicated domain engines.

### PART XL — IMPLEMENTATION ROADMAP

### 72\. Dependency-first implementation

* Repository reconciliation — Inspect all consumers, governance documents, storage contracts and neighbouring authoritative crates.

* Remove architectural duplication — Separate commercial organisations, shareholders, dividends, partnerships and general accounting from NPO.

* Foundation — Establish typed NPO entities, scope contracts and monetary evidence.

* Fund correctness — Implement authoritative fund balances, restrictions and accounting reconciliation.

* Donations and donors — Consolidate the two existing implementations.

* Grants and endowments — Implement agreement conditions, drawdowns, spending restrictions and closeout.

* Fundraising and pledges — Implement campaigns and contribution commitments.

* Programmes and projects — Implement mission-specific planning and accountability.

* Beneficiaries and humanitarian operations — Implement privacy-preserving assistance records.

* Volunteers and impact — Implement contributions, monitoring, evaluation and reproducible assessments.

* Continuous reporting — Integrate authoritative Accounting, Budgeting and Costing outputs.

* Governance and safeguarding — Implement specialised obligations and authoritative policy bindings.

* Offline and distributed operation — Verify delegated funding authority, isolation and reconciliation.

* Resilience and performance — Verify concurrent operations, interruption recovery and large-scale workloads.

* Migration and production assurance — Preserve historical records and complete conformance verification.

### PART XLI — ULTIMATE CHARACTERISTICS

### 73\. Target capabilities

Globally applicable

Offline-first

Self-hostable

Distributed

Federated

Concurrent

Resilient

Recoverable

Deterministic

Idempotent

Exact monetary arithmetic

Multi-currency

Multi-jurisdiction

Multi-organisation

Multi-Book

Donor accountability

Restricted fund management

Endowment management

Grant management

Humanitarian operations

Beneficiary protection

Impact measurement

Volunteer management

Continuous reporting

Privacy-first

Zero-trust integration

Auditable

Historically reproducible

Resource-aware

Database-neutral

Extensible

Interoperable

Backward-compatible

Safe Rust

These are design targets, not claims that the current implementation already satisfies them.

### PART XLII — FINAL ASSESSMENT

### 74\. Repository verification status

| Requirement                         | Status                             |
| ----------------------------------- | ---------------------------------- |
| Existing NPO directory              | Verified                           |
| Package manifest                    | Verified                           |
| lib.rs                              | Retrieved                          |
| npo.rs                              | Retrieved                          |
| npo_scale.rs                        | Fully retrieved through pagination |
| Existing function inventory         | Inspected                          |
| Hardcoded classifications           | Identified                         |
| Commercial domain duplication       | Identified                         |
| Financial reporting limitations     | Identified                         |
| Expanded architecture               | Specified                          |
| Concurrency and resilience          | Specified                          |
| Offline and distributed operation   | Specified                          |
| Complete cross-crate reconciliation | Outstanding                        |
| Independent per-file specifications | Outstanding                        |
| Implementation                      | Not performed                      |
| Compilation and testing             | Not performed                      |
| D4 freeze                           | Outstanding                        |

### 75\. Architectural conclusion

Vimbai NPO should become a comprehensive non-profit resource stewardship, programme accountability and social-impact engine.

It should not become another general accounting system hidden inside the NPO crate.

Its defining responsibilities shall be:

| Question                                       | Responsible component         |
| ---------------------------------------------- | ----------------------------- |
| Why were resources contributed?                | NPO                           |
| What restrictions apply to those resources?    | NPO                           |
| Which beneficiaries should receive assistance? | NPO under applicable policies |
| Has a grant condition been satisfied?          | NPO                           |
| What social outcomes were achieved?            | NPO                           |
| How should the transaction be recognised?      | Accounting                    |
| How should programme costs be allocated?       | Costing                       |
| How should budgets be controlled?              | Budgeting                     |
| How should assets be valued?                   | Assets                        |
| How is financial integrity guaranteed?         | Ledger Core                   |

NPO owns charitable purpose, restricted-resource accountability, donor stewardship and mission outcomes. Accounting owns financial recognition. Ledger Core owns financial transaction integrity.



## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 065 implementation handoff reconciliation.** Separate pledge, source credit, attributed contribution and acknowledgment; use the domain without inferring the Community Book's legal status. See [operation contracts](../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.


# Ownership

This file owns nonprofit fundraising, donor restrictions and project evidence.

# Does not own

This file does not own payment execution, custody or adjacent owner decisions.

# Invariants

Revision 53 source observation at 2187ba166dcc (blob c77281e3fe1d3cf4c244477b586d5e510f3fef6e): NPO has compiled activity and scale modules.

Proposed protected behavior: Track pledge, cash observation, donor restriction, allocation and receipts independently; never infer funds from pledge.

Revision 29 source observation at 2187ba166dcc (blob c77281e3fe1d3cf4c244477b586d5e510f3fef6e): The pinned crate has NPO and NPO Scale record handlers; recurring pledge processing can create a donation and receipt without independent settlement evidence.
Proposed protected behavior: Maintain pledge, donor intent, grant terms, observation, fund allocation, authorized use, accounting treatment and publication as separate states. No money is held or sent by Vimbai. Scope every operation to one authorized organization and Book. Unlock restricted value only through eligible purpose, actual source, approval, and a verified owner operation.

Observed pinned source `rust/crates/domains/npo/src/npo.rs:509` (`pub fn list_projects(`): The nonprofit service lists project records independently of its fund and donation functions.

Reconciliation rule: Preserve project ID and declared purpose across reporting snapshots, and never infer a grant receipt from the presence of a project record.

# Integration

```text
authorized restriction and contribution evidence
   ↓
scoped nonprofit or fund owner
   ↓
authorized financial consumer
```

# Scalability

No semantic limit is imposed on eligible accounts or amount precision. Apply explicit resource budgets.

# Determinism

Freeze input cuts and stable identity ordering, and retain exact values.

# Resource safety

Use Safe Rust with bounded native concurrency. Release staging work without deleting committed receipts.

# Errors

Distinguish refused, incomplete, invalid, conflict and unknown.

# Serialization

Separate holder/control scope, precise decimal amount with currency, ownership revision, source cut and typed owner receipt.

Version grant and restriction terms, source observation, fund identity and exact allocations; preserve legacy statuses as historical data, not independent proof.

# Testing

File-specific proposed acceptance (NotRun): Given synthetic project P with declared grant reference G and no receipt observation, project record remains present and grant receipt unresolved; create no donation or posting record.

Proposed acceptance IDs GCX09, GCX10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs NF01, NF02, NF03, NF04, NF07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

## Revision 29: protected contribution and restricted-use protocol

1. Admit a contribution case under authorized organization, Book, purpose,
   fund and expected restriction revision. A pledge occurrence has a unique
   schedule/period key and is not itself a source of cash. Capture donations
   against independently verified external cash evidence or independently
   approved acceptance of identified in-kind goods, not against a date alone.
   Record cash, custody and legal disposition facts separately.
2. Apply one verified source amount only to eligible fund/designation scope.
   Keep amount pledged, received, applied and still unfulfilled distinct.
   Unallocated balances stay with their rightful source. Record currency and
   exact values; never combine denominations before approved translation.
3. For usage, verify effective purpose, eligible evidence, approved amount,
   currency, unused availability and expected fund generation. Serialize
   competing use and preserve stable original allocation identity. Keep
   earmarked amount, actual recognition, authorized release and external
   settlement separate. Require independently qualified accounting
   treatment and verified ledger receipt where recognition is proposed.
4. Conditionally write movement and receipt under the same durable authority
   boundary. On acknowledgement loss compare the original fingerprint and
   read back the original effect. Unknown is not no effect. For a legacy
   partially recorded movement, repair projection only after independently
   reconciling the original, never by repeating the movement.
5. Freeze complete scoped history before creating a report. In the synthetic
   USD100 pledge / USD70 received / USD25 applied example, recognized
   unused restricted value is USD45 and unfulfilled pledge is USD30;
   neither is an independently verified bank balance. Exclude unsupported
   partial history from qualified totals and retain the original edition.
6. Before receipt or report release, independently confirm authorized
   audience and document bytes. Where consent or access is stale, omit
   source identity, protected links, attachments and derived detail. A
   restored archive never reactivates a membership or disclosure grant.


### Revision 78: Restricted-fund lifecycle and pledge-to-settlement evidence

**Status:** planned; FS78 acceptance cases NotRun. Preserve current APIs in npo.rs and npo_scale.rs. Separate the compatibility projection from any qualified financial status. Treat domain approval, custody and accounting as distinct.

1. At intake, bind original operation to Book, organisation, stable donation/pledge or grant identity, fund, exact native amount, currency, effective time and versioned authority. Exact replay returns prior outcome; changed meaning conflicts. Due is not received. Allocate only independently proven receipt evidence, with an explicit outstanding remainder. Preserve original pledge and receipt identities and all correction history.
2. Evaluate restrictions as of the requested ledger cut against donor or statutory authority, approved activity, period, amount and eligible purpose. Board-only approval cannot override donor terms. Reservations compare and update exact capacity by fund, restriction and currency under one authority revision; stale approvals fail. Posting belongs to Accounting and the ledger. No handler may send money, infer a posting or mark a request as disbursed.
3. Track award, requested and approved tranche, observed receipt, confirmed application, posting and restrictions separately. Activation commits original operation, effective terms, verified receipt application and outbox receipt in one backend transaction; if unavailable, reject qualification before financial writes. Later duplicate delivery reuses outcome. Retain explicit unresolved state if receipt connectivity or query is unavailable.
4. Closeout independently verifies source populations, spending, retained assets, restrictions and exact refundable residuals. A final report is not accepted disclosure or evidence of repayment. Amendments preserve historical versions; exact reconciliation requires matching all scoped owner IDs, not only row counts and amounts. Begin with typed readers and projection labels before enabling any new writer. Compare compatibility fixtures and verify the target backend atomically before activation.

## Rev165: Npo file-level implementation readiness

The pinned map contains 1,073 Rust paths. This overlay adds the remaining 966 colocated contracts and preserves original source and design content. [Acceptance and compatibility](NPO-ACCEPTANCE-165.md) documents the qualified boundary; new acceptance is NotRun. Legacy implementation remains unchanged. No source or workflow changed.
