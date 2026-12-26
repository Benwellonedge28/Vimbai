**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI PARTNERSHIPS

### Comprehensive partnership domain design specification

Target directory: `rust/crates/domains/partnerships/` Target readiness: D4 — implementation readiness Architecture: Modular, offline-first, concurrent, distributed, resilient, secure and internationally applicable. Implementation strategy: Expand and strengthen the existing crate without introducing a separate V2.

Vimbai Partnerships shall become a comprehensive partnership administration, agreement management, partner entitlement, profit appropriation, ownership transition, reconstitution and dissolution domain.

It shall support everything from two individuals operating a small business together to multinational professional partnerships with thousands of partners across multiple jurisdictions.

It must not become a separate accounting engine, equity ledger, financial ledger, valuation engine or organisation registry.

### PART I — REPOSITORY VERIFICATION

### 1\. Existing repository structure

I inspected the actual Vimbai repository through the Repository Manager.

Verified commit:

`07c9fce37104ed326af81eb91cf6749f9f10d170`

[View the existing Partnerships crate](https://github.com/Benwellonedge28/Vimbai/tree/07c9fce37104ed326af81eb91cf6749f9f10d170/rust/crates/domains/partnerships)

```text
rust/crates/domains/partnerships/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── agreement.rs
    ├── changes.rs
    ├── dissolution.rs
    ├── figures.rs
    ├── groups.rs
    └── revaluation.rs
```

### 61,253 bytes

Existing Rust source across seven files

groups.rs

16,375 bytes

changes.rs

11,571 bytes

revaluation.rs

10,387 bytes

agreement.rs

10,189 bytes

dissolution.rs

8,977 bytes

figures.rs

2,306 bytes

lib.rs

1,448 bytes

Unlike a completely new crate, Partnerships already has dedicated modules for agreements, changes in partnership composition, dissolution, revaluation and group operations.

The expansion shall preserve these existing responsibilities while correcting architectural and financial limitations.

### 2\. Verified agreement functionality

The existing `agreement.rs` exposes:

| Function            | Responsibility                                  |
| ------------------- | ----------------------------------------------- |
| create_agreement()  | Create a partnership agreement                  |
| get_agreement()     | Retrieve a scoped agreement                     |
| list_agreements()   | List agreements and filter by active status     |
| update_agreement()  | Modify existing agreement fields                |
| add_partner()       | Append a partner and increase recorded capital  |
| agreement_summary() | Calculate partner count and total contributions |

The existing implementation uses `vimbai_common::Money` and Book-scoped storage.

It already establishes the important principle that total contributed capital should be derived from partner contributions rather than accepted directly from callers.

However, the source reveals several issues:

* Agreement updates can modify existing fields, including potentially derived capital and partner information.

* Partner admission uses a read-modify-write operation requiring verified concurrency protection.

* Invalid stored capital in `add_partner()` can fall back to zero.

* Agreements are stored using loosely typed JSON.

* Agreement listing has a fixed 2,000-record retrieval limit.

* Contractual capital commitments are not clearly distinguished from actual committed accounting capital.

These must be corrected in the expanded implementation.

### 3\. Existing package manifest

The actual package is `vimbai_service_partnerships`.

```toml
[package]
name = "vimbai_service_partnerships"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The existing package name and workspace configuration shall be preserved.

The crate already enforces:

```rust
#![forbid(unsafe_code)]
```

### 4\. Existing architectural intent

The actual `lib.rs` identifies five services within the crate.

| Existing module | Responsibility                                           |
| --------------- | -------------------------------------------------------- |
| agreement.rs    | Partnership agreements, partners and contributed capital |
| changes.rs      | Admissions, retirements, deaths and settlements          |
| dissolution.rs  | Realisation of assets and settlement of obligations      |
| revaluation.rs  | Asset revaluation and goodwill treatment                 |
| groups.rs       | Family and community savings groups                      |
| figures.rs      | Shared partnership and group arithmetic                  |

The existing architecture explicitly establishes that:

* Non-profit organisations belong to `vimbai_service_npo`.

* Shared partnership arithmetic must not be duplicated.

* Records are scoped to the caller's Book.

* Partnership services do not transfer money.

* Journal drafts are retained with partnership records, while actual posting belongs to Accounting.

These boundaries shall be strengthened.

### 5\. Existing function inventory

### 5.1 Partnership changes

`src/changes.rs`

```rust
pub fn admit(...)
pub fn retire(...)
pub fn record_death(...)
pub fn list_changes(...)
pub fn settle_change(...)
```

### 5.2 Dissolution

`src/dissolution.rs`

```rust
pub fn dissolve(...)
pub fn list_dissolutions(...)
pub fn get_dissolution(...)
```

### 5.3 Shared arithmetic

`src/figures.rs`

```rust
pub fn partner_contribution(...)
pub fn total_capital(...)
pub fn partners_of(...)
pub fn group_pool_after(...)
```

### 5.4 Family and community groups

`src/groups.rs`

```rust
pub fn create_group(...)
pub fn list_groups(...)
pub fn get_group(...)
pub fn add_member(...)
pub fn list_members(...)
pub fn contribute(...)
pub fn list_contributions(...)
pub fn advance_cycle(...)
pub fn list_payouts(...)
```

### 5.5 Revaluation

`src/revaluation.rs`

```rust
pub fn revalue(...)
pub fn list_revaluations(...)
pub fn get_revaluation(...)
```

### 6\. Identified limitations

| Existing behaviour                                                                | Required correction                                                |
| --------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| Retirement payable calculated from supplied capital, current account and goodwill | Obtain authoritative financial balances and agreement entitlements |
| Death settlement excludes goodwill unconditionally                                | Apply the governing agreement and applicable law                   |
| Settling the same change twice is permitted                                       | Enforce idempotent settlement transitions                          |
| Invalid monetary values can become zero                                           | Explicit validation failure                                        |
| Dissolution figures derived from caller-provided values                           | Reconcile against committed accounting and settlement evidence     |
| Creditor discounts supplied independently                                         | Derive and reconcile against actual obligations and settlements    |
| Dissolution immediately recorded as completed                                     | Introduce a complete dissolution lifecycle                         |
| Goodwill treatment limited to one implemented journal treatment                   | Configurable, accounting-compliant treatment                       |
| Unchanged asset values classified as decreases of zero                            | Explicit unchanged classification                                  |
| Savings-group pool stored as a running total                                      | Derive and reconcile against authoritative financial records       |
| Group frequencies limited to weekly, biweekly and monthly                         | Configurable contribution schedules                                |
| Group payouts primarily retrieved as existing records                             | Complete payout entitlement and settlement lifecycle               |
| Fixed 2,000-record retrieval limits                                               | Indexed, paginated and streaming queries                           |
| Journal drafts retained without confirmed posting                                 | End-to-end accounting outcome reconciliation                       |
| Inconsistent not-found response semantics                                         | Typed and consistent domain errors                                 |

These are source-grounded observations. Whether underlying storage already protects particular operations against concurrency failures requires further verification.

### PART II — PURPOSE AND DOMAIN OWNERSHIP

### 7\. Supported partnership arrangements

The expanded crate shall support:

* General partnerships.

* Limited partnerships.

* Limited liability partnerships.

* Professional partnerships.

* Family business partnerships.

* Agricultural partnerships.

* Trading partnerships.

* Investment partnerships.

* International partnerships.

* Contractual joint ventures.

* Project-specific partnerships.

* Strategic business collaborations.

* Temporary partnerships.

* Family savings groups.

* Community savings groups.

* Rotating savings and credit associations.

* Accumulating savings and credit associations.

* Informal economic partnerships.

* Other legally recognised or contractual partnership arrangements.

Partnership classifications shall be extensible and jurisdiction-aware.

A savings group shall not automatically be classified as a legal partnership.

### 8\. Fundamental responsibilities

The Partnerships crate shall own:

| Responsibility              | Domain ownership                                             |
| --------------------------- | ------------------------------------------------------------ |
| Partnership agreements      | Contractual terms and obligations                            |
| Partner relationships       | Participation in a partnership                               |
| Partner classifications     | Contractual rights and responsibilities                      |
| Contribution commitments    | Agreed capital obligations                                   |
| Profit-sharing arrangements | Contractual allocation rules                                 |
| Loss-sharing arrangements   | Contractual responsibility for losses                        |
| Partner admissions          | Changes to partnership participation                         |
| Partner retirements         | Withdrawal and contractual entitlement                       |
| Partner deaths              | Succession and estate-related obligations                    |
| Partnership reconstitution  | Changes to the agreement and participation structure         |
| Goodwill allocation         | Partnership-specific entitlement treatment                   |
| Dissolution                 | Partnership winding-up arrangements                          |
| Settlement entitlement      | Amounts contractually due to partners                        |
| Savings groups              | Group rules, contribution obligations and payout entitlement |
| Joint ventures              | Partnership-specific participation arrangements              |

### 9\. Non-duplication boundaries

| Component              | Authoritative responsibility                                        |
| ---------------------- | ------------------------------------------------------------------- |
| ledger_core            | Financial transaction integrity and immutable financial records     |
| Ledger Services        | Authoritative ledger operations                                     |
| Accounting             | Recognition, journal posting, financial statements                  |
| Equity                 | Financial capital accounts, ownership instruments and distributions |
| Finance                | General financial analysis                                          |
| Assets                 | Asset valuation, depreciation and disposal                          |
| Treasury               | Cash, liquidity and settlement evidence                             |
| Investment             | Investment portfolios and investment calculations                   |
| Budgeting              | Budgets and budgetary control                                       |
| Costing                | Cost calculation and allocation                                     |
| Payroll                | Employment compensation                                             |
| Taxation               | Tax calculations and reporting                                      |
| Insurance              | Insurance policies and claims                                       |
| Risk                   | Risk assessment                                                     |
| Compliance             | Regulatory obligations                                              |
| Audit                  | Independent assurance                                               |
| Identity               | Authoritative identities                                            |
| Organisation authority | Legal entities and organisation structure                           |
| Security               | Approval and enforcement policies                                   |
| RBAC and ABAC          | Access authorisation                                                |
| Documents              | Agreement documents, rendering and storage                          |
| Runtime                | Scheduling, concurrency and execution                               |
| Offline Sync           | Synchronisation and conflict resolution                             |
| Database adapters      | Persistence and transaction isolation                               |
| Application            | Cross-domain workflow orchestration                                 |
| Common                 | Shared foundational and monetary types                              |

### Critical distinction between Partnerships and Equity

Partnerships shall own the contractual relationship and entitlement rules.

Equity and Accounting shall own the authoritative financial capital position.

For example, Partnerships determines that a retiring partner is entitled to an agreed share of goodwill. Accounting determines the appropriate recognition, and Ledger Core preserves the resulting financial transactions.

### PART III — TARGET ARCHITECTURE

### 10\. Architectural model

Individuals · Businesses · Professional firms · Communities · Joint ventures

Application orchestration

### Vimbai Partnerships

Agreements and partner relationships

Contributions and contractual entitlements

Profit and loss appropriation

Admission, retirement and succession

Revaluation and goodwill allocation

Reconstitution and dissolution

Community savings groups and joint ventures

Accounting

Equity

Assets

Finance

Treasury

Taxation

Compliance

Security

Documents

Ledger Core · Runtime · Storage · Common

This is a logical collaboration model. It does not authorise unrestricted domain-to-domain dependencies.

### PART IV — CRATE DIRECTORY STRUCTURE

### 11\. Root directory

```text
rust/crates/domains/partnerships/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── PARTNERSHIPS-DESIGN.md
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

### 12\. Foundation and shared models

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── partnership_context.rs
│   ├── organisation_context.rs
│   ├── book_context.rs
│   ├── effective_date.rs
│   ├── version.rs
│   ├── provenance.rs
│   ├── invariants.rs
│   └── validation.rs
│
├── model/
│   ├── mod.rs
│   ├── partnership.rs
│   ├── agreement.rs
│   ├── partner.rs
│   ├── participation.rs
│   ├── contribution.rs
│   ├── entitlement.rs
│   ├── appropriation.rs
│   ├── partner_change.rs
│   ├── settlement.rs
│   ├── dissolution.rs
│   └── savings_group.rs
│
└── contracts/
    ├── mod.rs
    ├── commands.rs
    ├── queries.rs
    ├── repository.rs
    ├── accounting_provider.rs
    ├── equity_provider.rs
    ├── valuation_provider.rs
    ├── identity_provider.rs
    ├── settlement_provider.rs
    ├── policy_provider.rs
    ├── evidence_provider.rs
    └── operation_outcome.rs
```

Shared models shall be defined once and consumed by the relevant subsystems.

### PART V — PARTNERSHIP REGISTRATION AND CLASSIFICATION

### 13\. Partnership registry

```text
src/registry/
├── mod.rs
├── partnership_registry.rs
├── partnership_reference.rs
├── partnership_profile.rs
├── partnership_name.rs
├── business_purpose.rs
├── operating_scope.rs
├── jurisdiction_binding.rs
├── organisation_binding.rs
├── book_binding.rs
│
├── classification/
│   ├── mod.rs
│   ├── classification_policy.rs
│   ├── general_partnership.rs
│   ├── limited_partnership.rs
│   ├── limited_liability_partnership.rs
│   ├── professional_partnership.rs
│   ├── contractual_partnership.rs
│   └── custom_classification.rs
│
└── lifecycle/
    ├── mod.rs
    ├── formation.rs
    ├── activation.rs
    ├── suspension.rs
    ├── continuation.rs
    ├── conversion_binding.rs
    ├── termination.rs
    └── archival.rs
```

This registry shall extend the authoritative organisation and Book records rather than creating another general organisation registry.

### PART VI — PARTNERSHIP AGREEMENTS

### 14\. Expand existing `agreement.rs`

```text
src/agreement/
├── mod.rs
├── agreement_registry.rs
├── agreement_definition.rs
├── agreement_reference.rs
├── agreement_version.rs
├── agreement_status.rs
├── agreement_summary.rs
│
├── formation/
│   ├── mod.rs
│   ├── agreement_creation.rs
│   ├── founding_partners.rs
│   ├── initial_contributions.rs
│   ├── formation_conditions.rs
│   ├── consent_evidence.rs
│   └── agreement_activation.rs
│
├── clauses/
│   ├── mod.rs
│   ├── clause_definition.rs
│   ├── business_purpose.rs
│   ├── partnership_duration.rs
│   ├── capital_obligation.rs
│   ├── profit_sharing.rs
│   ├── loss_sharing.rs
│   ├── partner_remuneration.rs
│   ├── interest_on_capital.rs
│   ├── interest_on_drawings.rs
│   ├── management_rights.rs
│   ├── voting_rights.rs
│   ├── admission_conditions.rs
│   ├── retirement_conditions.rs
│   ├── death_conditions.rs
│   ├── goodwill_treatment.rs
│   ├── transfer_restrictions.rs
│   ├── dispute_resolution.rs
│   ├── dissolution_conditions.rs
│   └── custom_clause.rs
│
├── amendments/
│   ├── mod.rs
│   ├── amendment_proposal.rs
│   ├── affected_clauses.rs
│   ├── amendment_validation.rs
│   ├── partner_consent.rs
│   ├── approval_binding.rs
│   ├── effective_date.rs
│   └── amendment_history.rs
│
├── interpretation/
│   ├── mod.rs
│   ├── applicable_terms.rs
│   ├── clause_precedence.rs
│   ├── conflicting_terms.rs
│   ├── jurisdictional_defaults.rs
│   └── interpretation_evidence.rs
│
└── documents/
    ├── mod.rs
    ├── agreement_document_binding.rs
    ├── signature_binding.rs
    ├── amendment_document_binding.rs
    ├── supporting_evidence.rs
    └── document_verification.rs
```

### 14.1 Agreement invariants

An activated agreement shall not be silently overwritten.

Every amendment must preserve the previous version, effective date, approval evidence and applicable partner rights.

Historical calculations must use the agreement version applicable to the relevant economic event.

### 14.2 Agreement lifecycle

Draft

Proposed terms and founding partners

Under review

Validation and partner consent

Approved

Required approvals obtained

Effective

Governing contractual version

Amended

New version with preserved history

Superseded or terminated

Historical obligations remain traceable

### PART VII — PARTNER MANAGEMENT

### 15\. Partner subsystem

```text
src/partners/
├── mod.rs
├── partner_registry.rs
├── partner_reference.rs
├── partner_profile.rs
├── participation_reference.rs
├── participation_status.rs
│
├── classifications/
│   ├── mod.rs
│   ├── general_partner.rs
│   ├── limited_partner.rs
│   ├── managing_partner.rs
│   ├── active_partner.rs
│   ├── dormant_partner.rs
│   ├── nominal_partner.rs
│   ├── corporate_partner.rs
│   ├── incoming_partner.rs
│   ├── outgoing_partner.rs
│   └── custom_partner_class.rs
│
├── rights/
│   ├── mod.rs
│   ├── profit_entitlement.rs
│   ├── capital_entitlement.rs
│   ├── management_rights.rs
│   ├── voting_rights.rs
│   ├── information_rights.rs
│   ├── withdrawal_rights.rs
│   └── residual_asset_rights.rs
│
├── obligations/
│   ├── mod.rs
│   ├── capital_commitment.rs
│   ├── loss_obligation.rs
│   ├── liability_obligation.rs
│   ├── fiduciary_obligation.rs
│   ├── confidentiality_obligation.rs
│   └── contractual_obligation.rs
│
└── lifecycle/
    ├── mod.rs
    ├── registration.rs
    ├── admission_binding.rs
    ├── participation_change.rs
    ├── suspension.rs
    ├── retirement_binding.rs
    ├── succession_binding.rs
    └── historical_participation.rs
```

A partner may be an individual, organisation or another legally eligible entity.

Being a partner shall not automatically grant access to Vimbai Books.

### PART VIII — CAPITAL CONTRIBUTIONS

### 16\. Contribution management

```text
src/contributions/
├── mod.rs
├── contribution_registry.rs
├── contribution_commitment.rs
├── contribution_reference.rs
├── contribution_status.rs
│
├── types/
│   ├── mod.rs
│   ├── monetary_contribution.rs
│   ├── non_monetary_contribution.rs
│   ├── asset_contribution.rs
│   ├── intellectual_property.rs
│   ├── service_contribution.rs
│   ├── additional_contribution.rs
│   └── deferred_contribution.rs
│
├── commitments/
│   ├── mod.rs
│   ├── agreed_capital.rs
│   ├── contribution_schedule.rs
│   ├── capital_call.rs
│   ├── outstanding_commitment.rs
│   ├── commitment_amendment.rs
│   └── default_binding.rs
│
├── fulfilment/
│   ├── mod.rs
│   ├── contribution_confirmation.rs
│   ├── partial_fulfilment.rs
│   ├── valuation_binding.rs
│   ├── settlement_evidence.rs
│   ├── accounting_binding.rs
│   └── contribution_reconciliation.rs
│
└── corrections/
    ├── mod.rs
    ├── contribution_adjustment.rs
    ├── rejected_contribution.rs
    ├── reversal_binding.rs
    └── correction_history.rs
```

### 17\. Capital classifications

The system must distinguish:

| Capital concept          | Meaning                                         |
| ------------------------ | ----------------------------------------------- |
| Agreed capital           | Capital specified by the agreement              |
| Committed capital        | Capital a partner has undertaken to provide     |
| Contributed capital      | Contributions supported by evidence             |
| Recognised capital       | Capital recognised by Accounting                |
| Outstanding capital      | Unfulfilled contribution obligations            |
| Withdrawn capital        | Capital withdrawn through authorised operations |
| Current capital position | Authoritative financial capital balance         |

A contribution commitment must not automatically increase recognised equity.

### PART IX — PARTNER CAPITAL AND CURRENT ACCOUNTS

### 18\. Capital account integration

```text
src/capital/
├── mod.rs
├── capital_context.rs
├── capital_method.rs
├── capital_account_binding.rs
├── current_account_binding.rs
│
├── methods/
│   ├── mod.rs
│   ├── fixed_capital.rs
│   ├── fluctuating_capital.rs
│   ├── hybrid_capital.rs
│   └── custom_capital_method.rs
│
├── entitlements/
│   ├── mod.rs
│   ├── capital_entitlement.rs
│   ├── current_account_entitlement.rs
│   ├── capital_adjustment.rs
│   ├── capital_reallocation.rs
│   └── capital_deficiency.rs
│
└── reconciliation/
    ├── mod.rs
    ├── capital_position_binding.rs
    ├── contribution_reconciliation.rs
    ├── partner_balance_reconciliation.rs
    └── reconciliation_evidence.rs
```

The Partnerships crate shall not maintain independent capital-account balances.

It shall consume authoritative balances from Equity and Accounting and apply partnership-specific contractual rules.

### PART X — PROFIT AND LOSS APPROPRIATION

### 19\. Appropriation subsystem

```text
src/appropriation/
├── mod.rs
├── appropriation_context.rs
├── appropriation_plan.rs
├── appropriation_period.rs
├── appropriation_snapshot.rs
│
├── ratios/
│   ├── mod.rs
│   ├── profit_sharing_ratio.rs
│   ├── loss_sharing_ratio.rs
│   ├── capital_based_ratio.rs
│   ├── time_weighted_ratio.rs
│   ├── performance_based_ratio.rs
│   ├── tiered_ratio.rs
│   ├── residual_ratio.rs
│   ├── ratio_validation.rs
│   └── ratio_version.rs
│
├── adjustments/
│   ├── mod.rs
│   ├── partner_salary.rs
│   ├── partner_commission.rs
│   ├── interest_on_capital.rs
│   ├── interest_on_drawings.rs
│   ├── guaranteed_entitlement.rs
│   ├── priority_allocation.rs
│   └── contractual_reserve.rs
│
├── allocation/
│   ├── mod.rs
│   ├── distributable_profit_binding.rs
│   ├── distributable_loss_binding.rs
│   ├── allocation_sequence.rs
│   ├── profit_allocation.rs
│   ├── loss_allocation.rs
│   ├── residual_allocation.rs
│   ├── deficiency_allocation.rs
│   └── rounding_reconciliation.rs
│
└── execution/
    ├── mod.rs
    ├── appropriation_preview.rs
    ├── appropriation_validation.rs
    ├── approval_binding.rs
    ├── accounting_request.rs
    ├── committed_appropriation.rs
    ├── appropriation_reversal.rs
    └── appropriation_reconciliation.rs
```

### 20\. Profit appropriation illustration

### Illustrative partnership appropriation

Profit available for appropriation

Partner A salary allowance

Partner B salary allowance

Total interest on capital

Residual profit-sharing ratio

60:40

Residual profit or loss

### $80,000.00

Partner A residual share

### $48,000.00

Partner B residual share

### $32,000.00

Illustrative calculation only. Actual treatment of allowances, interest and losses depends on the governing agreement and accounting framework.

The production implementation shall support any number of partners and configurable appropriation sequences.

It must not assume that capital contribution ratios, voting ratios and profit-sharing ratios are identical.

### PART XI — PARTNER DRAWINGS AND WITHDRAWALS

### 21\. Drawings subsystem

```text
src/drawings/
├── mod.rs
├── drawing_request.rs
├── drawing_reference.rs
├── drawing_policy.rs
├── drawing_entitlement.rs
├── periodic_drawings.rs
├── exceptional_drawings.rs
├── non_monetary_drawings.rs
├── drawing_limit.rs
├── interest_on_drawings.rs
├── capital_withdrawal.rs
├── drawing_approval_binding.rs
├── settlement_binding.rs
├── accounting_binding.rs
└── drawing_reconciliation.rs
```

Drawings, remuneration, capital withdrawals, profit distributions and loan repayments must remain distinguishable.

### PART XII — PARTNER LOANS

### 22\. Partner financing relationships

```text
src/partner_loans/
├── mod.rs
├── partner_loan_reference.rs
├── financing_agreement.rs
├── partner_advance.rs
├── partnership_advance.rs
├── loan_terms_binding.rs
├── interest_binding.rs
├── repayment_schedule_binding.rs
├── capital_conversion.rs
├── settlement_priority.rs
├── accounting_binding.rs
└── loan_reconciliation.rs
```

General lending, interest calculations and financial instrument management shall remain with their authoritative components.

Partnerships owns the relationship between the financing arrangement and the partnership agreement.

### PART XIII — PARTNERSHIP CHANGES

### 23\. Expand existing `changes.rs`

```text
src/changes/
├── mod.rs
├── change_registry.rs
├── change_reference.rs
├── change_type.rs
├── change_status.rs
├── effective_date.rs
├── change_plan.rs
│
├── admission/
│   ├── mod.rs
│   ├── admission_request.rs
│   ├── eligibility.rs
│   ├── existing_partner_consent.rs
│   ├── incoming_capital.rs
│   ├── goodwill_entitlement.rs
│   ├── revised_profit_ratio.rs
│   ├── sacrificing_ratio.rs
│   ├── admission_agreement.rs
│   ├── admission_approval.rs
│   └── admission_completion.rs
│
├── retirement/
│   ├── mod.rs
│   ├── retirement_notice.rs
│   ├── retirement_conditions.rs
│   ├── retirement_date.rs
│   ├── capital_entitlement.rs
│   ├── current_account_entitlement.rs
│   ├── goodwill_entitlement.rs
│   ├── accrued_profit_entitlement.rs
│   ├── outstanding_obligations.rs
│   ├── gaining_ratio.rs
│   ├── retirement_settlement.rs
│   └── retirement_completion.rs
│
├── death/
│   ├── mod.rs
│   ├── death_notification.rs
│   ├── death_evidence_binding.rs
│   ├── estate_reference.rs
│   ├── executor_reference.rs
│   ├── succession_conditions.rs
│   ├── capital_entitlement.rs
│   ├── accrued_profit_entitlement.rs
│   ├── goodwill_entitlement.rs
│   ├── insurance_binding.rs
│   ├── estate_settlement.rs
│   └── succession_completion.rs
│
├── withdrawal/
│   ├── mod.rs
│   ├── voluntary_withdrawal.rs
│   ├── compulsory_withdrawal.rs
│   ├── expulsion_conditions.rs
│   ├── dispute_binding.rs
│   └── withdrawal_completion.rs
│
└── other/
    ├── mod.rs
    ├── incapacity.rs
    ├── insolvency_binding.rs
    ├── partner_class_change.rs
    ├── participation_transfer.rs
    └── contractual_change.rs
```

### 24\. Reconstitution workflow

Change proposed

Admission, retirement, death or transfer

Agreement evaluated

Applicable rights and obligations identified

Financial position obtained

Authoritative capital, assets and liabilities

Entitlements calculated

Goodwill, profit shares and settlement obligations

Approvals obtained

Required partner and security authorisations

Accounting committed

Financial consequences recorded by authoritative components

Agreement reconstituted

New participation structure becomes effective

No partner shall be removed from historical records merely because their participation has ended.

### PART XIV — OWNERSHIP TRANSFERS AND SUCCESSION

### 25\. Participation transfers

```text
src/transfers/
├── mod.rs
├── transfer_request.rs
├── transferor_reference.rs
├── transferee_reference.rs
├── participation_interest.rs
├── partial_transfer.rs
├── complete_transfer.rs
├── transfer_restrictions.rs
├── preemption_rights.rs
├── right_of_first_refusal.rs
├── valuation_binding.rs
├── consideration_binding.rs
├── partner_consent.rs
├── transfer_approval.rs
├── equity_binding.rs
└── transfer_completion.rs
```

### 26\. Succession planning

```text
src/succession/
├── mod.rs
├── succession_plan.rs
├── nominated_successor.rs
├── estate_entitlement.rs
├── inheritance_binding.rs
├── buyout_arrangement.rs
├── continuity_agreement.rs
├── successor_eligibility.rs
├── succession_approval.rs
└── succession_reconciliation.rs
```

The crate shall not become a general inheritance, estate administration or legal identity engine.

### PART XV — REVALUATION

### 27\. Expand existing `revaluation.rs`

```text
src/revaluation/
├── mod.rs
├── revaluation_registry.rs
├── revaluation_request.rs
├── revaluation_context.rs
├── revaluation_date.rs
├── revaluation_snapshot.rs
│
├── assets/
│   ├── mod.rs
│   ├── asset_reference.rs
│   ├── carrying_value_binding.rs
│   ├── revised_value_binding.rs
│   ├── upward_adjustment.rs
│   ├── downward_adjustment.rs
│   └── unchanged_value.rs
│
├── liabilities/
│   ├── mod.rs
│   ├── liability_reference.rs
│   ├── liability_adjustment.rs
│   ├── unrecorded_liability_binding.rs
│   └── contingent_obligation_binding.rs
│
├── allocation/
│   ├── mod.rs
│   ├── revaluation_gain.rs
│   ├── revaluation_loss.rs
│   ├── net_revaluation_result.rs
│   ├── existing_partner_allocation.rs
│   ├── applicable_ratio.rs
│   └── allocation_reconciliation.rs
│
└── execution/
    ├── mod.rs
    ├── revaluation_preview.rs
    ├── valuation_evidence.rs
    ├── approval_binding.rs
    ├── accounting_binding.rs
    ├── committed_revaluation.rs
    └── revaluation_reconciliation.rs
```

Assets and Accounting shall determine authoritative valuations and recognition.

Partnerships shall determine how the contractual consequences of an authorised revaluation are allocated among partners.

### PART XVI — GOODWILL

### 28\. Partnership goodwill treatment

```text
src/goodwill/
├── mod.rs
├── goodwill_context.rs
├── goodwill_reference.rs
├── goodwill_policy.rs
├── goodwill_treatment.rs
│
├── valuation/
│   ├── mod.rs
│   ├── agreed_value.rs
│   ├── valuation_provider_binding.rs
│   ├── average_profit_binding.rs
│   ├── super_profit_binding.rs
│   ├── capitalisation_binding.rs
│   └── valuation_evidence.rs
│
├── allocation/
│   ├── mod.rs
│   ├── existing_partner_entitlement.rs
│   ├── incoming_partner_premium.rs
│   ├── outgoing_partner_entitlement.rs
│   ├── sacrificing_ratio.rs
│   ├── gaining_ratio.rs
│   └── allocation_reconciliation.rs
│
├── treatments/
│   ├── mod.rs
│   ├── premium_contribution.rs
│   ├── capital_adjustment.rs
│   ├── recognised_goodwill_binding.rs
│   ├── write_off_binding.rs
│   ├── memorandum_treatment.rs
│   └── non_recognition.rs
│
└── verification/
    ├── mod.rs
    ├── agreement_compliance.rs
    ├── accounting_policy_binding.rs
    ├── treatment_validation.rs
    └── goodwill_reconciliation.rs
```

An agreed goodwill amount does not automatically qualify for recognition as an accounting asset.

The system must distinguish contractual goodwill compensation from recognised goodwill under the applicable accounting framework.

### 29\. Sacrificing and gaining ratios

### Illustrative admission of a new partner

Partner A's old share

60%

Incoming partner's share

20%

Partner A's revised share

45%

Old profit-sharing arrangementNew profit-sharing arrangement

Partner A

60% → 45%

Partner B

40% → 35%

Incoming partner

0% → 20%

Agreed goodwill valuation (USD)

Partner A's sacrificed share

15%

Partner B's sacrificed share

5%

Incoming partner's illustrative goodwill share

### $10,000.00

A negative sacrificed share represents a gain. Actual compensation depends on the agreement and permitted accounting treatment.

### PART XVII — PARTNER SETTLEMENTS

### 30\. Settlement subsystem

```text
src/settlements/
├── mod.rs
├── settlement_registry.rs
├── settlement_reference.rs
├── settlement_status.rs
├── settlement_entitlement.rs
│
├── calculation/
│   ├── mod.rs
│   ├── capital_balance_binding.rs
│   ├── current_account_binding.rs
│   ├── goodwill_entitlement.rs
│   ├── accrued_profit_entitlement.rs
│   ├── loan_balance_binding.rs
│   ├── outstanding_obligations.rs
│   ├── deductions.rs
│   └── net_settlement.rs
│
├── arrangements/
│   ├── mod.rs
│   ├── immediate_settlement.rs
│   ├── instalment_settlement.rs
│   ├── deferred_settlement.rs
│   ├── non_monetary_settlement.rs
│   ├── loan_conversion.rs
│   └── estate_settlement.rs
│
├── execution/
│   ├── mod.rs
│   ├── settlement_request.rs
│   ├── settlement_approval.rs
│   ├── external_settlement_binding.rs
│   ├── settlement_confirmation.rs
│   ├── partial_settlement.rs
│   ├── final_settlement.rs
│   └── settlement_cancellation.rs
│
└── reconciliation/
    ├── mod.rs
    ├── outstanding_settlement.rs
    ├── duplicate_settlement_guard.rs
    ├── accounting_reconciliation.rs
    ├── settlement_evidence.rs
    └── uncertain_outcome.rs
```

The existing behaviour permitting repeated settlement must be retired.

A settlement shall not be marked completed merely because a caller requests it.

### PART XVIII — PARTNERSHIP DISSOLUTION

### 31\. Expand existing `dissolution.rs`

```text
src/dissolution/
├── mod.rs
├── dissolution_registry.rs
├── dissolution_reference.rs
├── dissolution_context.rs
├── dissolution_status.rs
├── dissolution_plan.rs
│
├── initiation/
│   ├── mod.rs
│   ├── voluntary_dissolution.rs
│   ├── contractual_expiry.rs
│   ├── compulsory_dissolution.rs
│   ├── insolvency_binding.rs
│   ├── court_order_binding.rs
│   └── dissolution_approval.rs
│
├── realisation/
│   ├── mod.rs
│   ├── realisation_plan.rs
│   ├── asset_inventory_binding.rs
│   ├── asset_sale_binding.rs
│   ├── asset_takeover.rs
│   ├── non_cash_distribution.rs
│   ├── realisation_gain.rs
│   ├── realisation_loss.rs
│   ├── realisation_expenses.rs
│   └── realisation_reconciliation.rs
│
├── liabilities/
│   ├── mod.rs
│   ├── creditor_register_binding.rs
│   ├── outstanding_obligations.rs
│   ├── creditor_settlement_binding.rs
│   ├── creditor_discount.rs
│   ├── contingent_liabilities.rs
│   ├── partner_loan_binding.rs
│   └── liability_reconciliation.rs
│
├── distribution/
│   ├── mod.rs
│   ├── distribution_priority.rs
│   ├── available_resources_binding.rs
│   ├── partner_capital_entitlement.rs
│   ├── partner_current_entitlement.rs
│   ├── realisation_result_allocation.rs
│   ├── residual_distribution.rs
│   ├── interim_distribution.rs
│   ├── piecemeal_distribution.rs
│   └── distribution_reconciliation.rs
│
├── insolvency/
│   ├── mod.rs
│   ├── capital_deficiency.rs
│   ├── insolvent_partner.rs
│   ├── deficiency_allocation.rs
│   ├── maximum_loss_method.rs
│   ├── jurisdictional_rule_binding.rs
│   └── insolvency_evidence.rs
│
└── closure/
    ├── mod.rs
    ├── final_accounting_binding.rs
    ├── final_partner_settlement.rs
    ├── unresolved_obligations.rs
    ├── final_reconciliation.rs
    ├── closure_approval.rs
    ├── dissolution_report.rs
    └── archival.rs
```

### 32\. Dissolution distribution sequence

### Illustrative winding-up sequence

1

Realise partnership assets

Obtain actual disposal and valuation evidence

2

Determine available resources

Reconcile realised proceeds and existing cash

3

Settle applicable external obligations

Follow legally applicable priority rules

4

Resolve partner financing obligations

Distinguish loans from capital

5

Allocate realisation gains and losses

Apply the governing agreement

6

Settle partner capital entitlements

Account for deficiencies and outstanding claims

7

Distribute remaining resources

Complete final reconciliation

The legally applicable order of priority must be resolved from jurisdictional requirements and governing agreements, not universally hardcoded.

Dissolution shall support operations extending over months or years.

A partnership may be dissolved while unresolved claims, receivables, liabilities and settlements remain outstanding.

### PART XIX — RECONSTITUTION AND CONTINUITY

### 33\. Partnership reconstitution

```text
src/reconstitution/
├── mod.rs
├── reconstitution_plan.rs
├── previous_agreement.rs
├── revised_agreement.rs
├── previous_partner_structure.rs
├── revised_partner_structure.rs
├── revised_capital_commitments.rs
├── revised_profit_sharing.rs
├── revised_loss_sharing.rs
├── continuity_conditions.rs
├── effective_date.rs
├── accounting_transition_binding.rs
├── reconstitution_approval.rs
└── reconstitution_verification.rs
```

The system must distinguish changes in partner composition from the dissolution of the underlying business.

### PART XX — JOINT VENTURES

### 34\. Joint venture arrangements

```text
src/joint_ventures/
├── mod.rs
├── venture_registry.rs
├── venture_reference.rs
├── venture_agreement.rs
├── venture_purpose.rs
├── venture_duration.rs
│
├── participants/
│   ├── mod.rs
│   ├── participant_reference.rs
│   ├── participation_interest.rs
│   ├── contribution_commitment.rs
│   ├── management_rights.rs
│   └── joint_control_binding.rs
│
├── operations/
│   ├── mod.rs
│   ├── shared_resource_binding.rs
│   ├── shared_cost_binding.rs
│   ├── revenue_entitlement.rs
│   ├── expense_obligation.rs
│   ├── venture_milestone.rs
│   └── performance_binding.rs
│
├── accounting/
│   ├── mod.rs
│   ├── arrangement_classification_binding.rs
│   ├── participant_entitlement.rs
│   ├── financial_reporting_binding.rs
│   └── venture_reconciliation.rs
│
└── closure/
    ├── mod.rs
    ├── venture_completion.rs
    ├── residual_asset_entitlement.rs
    ├── outstanding_obligations.rs
    └── venture_termination.rs
```

Accounting shall own the determination and application of appropriate joint-arrangement accounting, including applicable IFRS 11 requirements.

### PART XXI — FAMILY AND COMMUNITY SAVINGS GROUPS

### 35\. Expand existing `groups.rs`

The actual repository places the family-community-group service inside Partnerships.

This functionality shall be preserved and isolated into a dedicated subsystem rather than duplicated.

If a separate Community domain is established as the authoritative owner, the group subsystem can later be relocated through an approved migration.

```text
src/groups/
├── mod.rs
├── group_registry.rs
├── group_reference.rs
├── group_definition.rs
├── group_status.rs
├── group_agreement.rs
│
├── classifications/
│   ├── mod.rs
│   ├── family_savings_group.rs
│   ├── community_savings_group.rs
│   ├── rotating_savings_group.rs
│   ├── accumulating_savings_group.rs
│   ├── mutual_assistance_group.rs
│   └── custom_group.rs
│
├── members/
│   ├── mod.rs
│   ├── member_registry.rs
│   ├── member_reference.rs
│   ├── member_admission.rs
│   ├── member_contribution_obligation.rs
│   ├── member_entitlement.rs
│   ├── member_status.rs
│   ├── member_withdrawal.rs
│   └── membership_history.rs
│
├── schedules/
│   ├── mod.rs
│   ├── contribution_schedule.rs
│   ├── recurrence_rule.rs
│   ├── contribution_due_date.rs
│   ├── meeting_schedule.rs
│   ├── schedule_amendment.rs
│   └── scheduler_binding.rs
│
├── cycles/
│   ├── mod.rs
│   ├── cycle_definition.rs
│   ├── cycle_reference.rs
│   ├── cycle_opening.rs
│   ├── cycle_progress.rs
│   ├── cycle_completion.rs
│   ├── cycle_reconciliation.rs
│   └── cycle_history.rs
│
├── contributions/
│   ├── mod.rs
│   ├── contribution_obligation.rs
│   ├── contribution_record.rs
│   ├── partial_contribution.rs
│   ├── advance_contribution.rs
│   ├── missed_contribution.rs
│   ├── additional_contribution.rs
│   ├── contribution_confirmation.rs
│   └── contribution_reconciliation.rs
│
├── pool/
│   ├── mod.rs
│   ├── pool_definition.rs
│   ├── committed_pool_binding.rs
│   ├── available_pool.rs
│   ├── reserved_pool.rs
│   ├── outstanding_contributions.rs
│   └── pool_reconciliation.rs
│
├── payouts/
│   ├── mod.rs
│   ├── payout_policy.rs
│   ├── payout_schedule.rs
│   ├── payout_order.rs
│   ├── payout_entitlement.rs
│   ├── payout_eligibility.rs
│   ├── payout_request.rs
│   ├── payout_approval.rs
│   ├── settlement_binding.rs
│   ├── partial_payout.rs
│   ├── payout_confirmation.rs
│   └── payout_reconciliation.rs
│
├── mutual_assistance/
│   ├── mod.rs
│   ├── assistance_rule.rs
│   ├── assistance_request.rs
│   ├── emergency_assistance.rs
│   ├── assistance_entitlement.rs
│   └── assistance_settlement_binding.rs
│
├── lending/
│   ├── mod.rs
│   ├── group_lending_policy.rs
│   ├── member_loan_eligibility.rs
│   ├── loan_reference.rs
│   ├── loan_approval_binding.rs
│   ├── repayment_binding.rs
│   └── loan_reconciliation.rs
│
└── governance/
    ├── mod.rs
    ├── group_constitution.rs
    ├── group_decision.rs
    ├── voting_rules.rs
    ├── member_consent.rs
    ├── default_policy.rs
    ├── dispute_binding.rs
    └── group_dissolution.rs
```

### 36\. Rotating savings group illustration

### Community savings group

Number of members

Contribution per member (USD)

Expected pool per cycle

### $500.00

Cycles per full rotation

### 10

Each member's total contributions

### $500.00

1

2

3

4

5

6

7

8

9

10

Illustrative rotation with one recipient per cycle, full contributions and no fees or defaults. Vimbai records the arrangement; it does not transfer the money.

Group members may participate across countries and jurisdictions.

Membership eligibility, Vimbai account requirements, payout rules and contribution schedules shall be configurable according to the applicable Book and product policies.

### PART XXII — PARTNERSHIP GOVERNANCE

### 37\. Governance subsystem

```text
src/governance/
├── mod.rs
├── governance_profile.rs
├── governing_agreement.rs
├── management_structure.rs
│
├── authority/
│   ├── mod.rs
│   ├── managing_partner_authority.rs
│   ├── delegated_authority.rs
│   ├── reserved_decisions.rs
│   ├── contractual_authority.rs
│   └── authority_binding.rs
│
├── voting/
│   ├── mod.rs
│   ├── voting_entitlement.rs
│   ├── voting_weight.rs
│   ├── quorum_requirement.rs
│   ├── majority_requirement.rs
│   ├── unanimous_consent.rs
│   └── voting_evidence.rs
│
├── decisions/
│   ├── mod.rs
│   ├── decision_proposal.rs
│   ├── meeting_reference.rs
│   ├── resolution_reference.rs
│   ├── partner_consent.rs
│   └── decision_history.rs
│
└── accountability/
    ├── mod.rs
    ├── fiduciary_obligation.rs
    ├── conflict_of_interest.rs
    ├── related_party_binding.rs
    ├── agreement_violation.rs
    └── corrective_action_binding.rs
```

Contractual management rights do not replace technical authorisation through RBAC, ABAC and Security.

### PART XXIII — DISPUTES AND CONTRACTUAL DEFAULTS

### 38\. Dispute management

```text
src/disputes/
├── mod.rs
├── dispute_reference.rs
├── dispute_type.rs
├── affected_agreement.rs
├── affected_partners.rs
├── disputed_entitlement.rs
├── dispute_evidence.rs
├── negotiation_record.rs
├── mediation_binding.rs
├── arbitration_binding.rs
├── legal_proceeding_binding.rs
├── resolution_agreement.rs
├── settlement_binding.rs
└── dispute_closure.rs
```

### 39\. Default management

```text
src/defaults/
├── mod.rs
├── contractual_default.rs
├── contribution_default.rs
├── obligation_default.rs
├── group_contribution_default.rs
├── breach_notification.rs
├── remedy_period.rs
├── contractual_remedy.rs
├── penalty_policy_binding.rs
├── waiver.rs
├── dispute_binding.rs
└── default_resolution.rs
```

Vimbai shall record disputes and authorised resolutions. It shall not independently adjudicate legal disputes.

### PART XXIV — ACCOUNTING INTEGRATION

### 40\. Partnership accounting contracts

```text
src/accounting/
├── mod.rs
├── accounting_context.rs
├── partnership_dimension_binding.rs
├── partner_dimension_binding.rs
├── venture_dimension_binding.rs
├── group_dimension_binding.rs
│
├── facts/
│   ├── mod.rs
│   ├── capital_contribution_fact.rs
│   ├── capital_withdrawal_fact.rs
│   ├── partner_drawing_fact.rs
│   ├── partner_remuneration_fact.rs
│   ├── interest_on_capital_fact.rs
│   ├── interest_on_drawings_fact.rs
│   ├── profit_appropriation_fact.rs
│   ├── loss_appropriation_fact.rs
│   ├── goodwill_entitlement_fact.rs
│   ├── partner_admission_fact.rs
│   ├── partner_retirement_fact.rs
│   ├── estate_entitlement_fact.rs
│   ├── realisation_fact.rs
│   ├── dissolution_distribution_fact.rs
│   ├── group_contribution_fact.rs
│   └── group_payout_fact.rs
│
├── recognition/
│   ├── mod.rs
│   ├── accounting_request.rs
│   ├── journal_draft_binding.rs
│   ├── recognition_status.rs
│   ├── committed_outcome.rs
│   ├── rejected_outcome.rs
│   ├── uncertain_outcome.rs
│   └── reversal_binding.rs
│
└── reconciliation/
    ├── mod.rs
    ├── capital_reconciliation.rs
    ├── appropriation_reconciliation.rs
    ├── settlement_reconciliation.rs
    ├── goodwill_reconciliation.rs
    ├── dissolution_reconciliation.rs
    ├── group_pool_reconciliation.rs
    └── reconciliation_evidence.rs
```

The existing journal-draft functionality shall evolve into typed economic facts and accounting requests.

Accounting shall determine authoritative debit and credit treatment.

### 41\. End-to-end financial processing

Partnership operation entered

Contribution, drawing, admission or settlement

Contractual validation

Agreement terms and partner entitlements evaluated

Application orchestration

Coordinates the authorised operation

Accounting recognition

Applicable accounting treatment determined

Ledger Core commit

Financial transaction durably recorded

Partnership reconciliation

Contractual and financial outcomes reconciled

Continuous reporting

Updated committed financial information available

Users shall not need to wait until month-end or year-end to view their committed partnership financial position.

Provisional profit entitlements must remain distinguishable from approved and posted appropriations.

### PART XXV — EXACT MONETARY ARITHMETIC

### 42\. Expand existing `figures.rs`

```text
src/figures/
├── mod.rs
├── contribution_total.rs
├── commitment_total.rs
├── entitlement_total.rs
├── ratio_validation.rs
├── proportional_allocation.rs
├── residual_allocation.rs
├── sacrificing_ratio.rs
├── gaining_ratio.rs
├── time_weighted_allocation.rs
├── capital_deficiency.rs
├── settlement_total.rs
├── group_pool_binding.rs
└── reconciliation.rs
```

This subsystem shall contain partnership-specific arithmetic only.

It must use the authoritative monetary representation from `vimbai_common::Money`.

### Mandatory monetary requirements

* No binary floating-point representation for financial amounts.

* No silent conversion of invalid monetary values to zero.

* No independent Money implementation.

* No unexplained rounding differences.

* No addition of different currencies without an authorised conversion.

* No caller-controlled authoritative totals.

* Deterministic allocation of residual monetary units.

* Exact reconciliation between allocated amounts and distributable totals.

* Compliance with Vimbai's authoritative monetary precision policy.

General-purpose arithmetic and financial mathematics shall remain with their authoritative components.

### PART XXVI — TAXATION AND JURISDICTIONAL REQUIREMENTS

### 43\. Tax integration

```text
src/taxation/
├── mod.rs
├── partnership_tax_context.rs
├── partner_tax_reference.rs
├── profit_allocation_binding.rs
├── pass_through_tax_binding.rs
├── withholding_tax_binding.rs
├── partner_remuneration_binding.rs
├── capital_gain_binding.rs
├── cross_border_tax_binding.rs
├── tax_reporting_binding.rs
└── tax_reconciliation.rs
```

### 44\. Jurisdictional policies

```text
src/jurisdiction/
├── mod.rs
├── jurisdiction_reference.rs
├── governing_law_binding.rs
├── legal_classification_binding.rs
├── default_agreement_rules.rs
├── partner_liability_binding.rs
├── registration_requirement_binding.rs
├── dissolution_priority_binding.rs
├── cross_border_requirement_binding.rs
└── jurisdictional_policy_resolution.rs
```

The crate must not assume that partnership law, taxation or liability rules are identical worldwide.

### PART XXVII — FINANCIAL AND CONTRACTUAL REPORTING

### 45\. Reporting subsystem

```text
src/reporting/
├── mod.rs
├── reporting_context.rs
├── reporting_period.rs
├── reporting_snapshot.rs
│
├── agreements/
│   ├── mod.rs
│   ├── agreement_register.rs
│   ├── agreement_summary.rs
│   ├── agreement_history.rs
│   └── contractual_obligations.rs
│
├── partners/
│   ├── mod.rs
│   ├── partner_register.rs
│   ├── partner_entitlement_report.rs
│   ├── contribution_report.rs
│   ├── outstanding_commitments.rs
│   ├── partner_drawings_report.rs
│   └── partner_settlement_report.rs
│
├── financial/
│   ├── mod.rs
│   ├── capital_accounts_binding.rs
│   ├── current_accounts_binding.rs
│   ├── appropriation_statement_binding.rs
│   ├── profit_and_loss_binding.rs
│   ├── financial_position_binding.rs
│   └── cash_flow_binding.rs
│
├── changes/
│   ├── mod.rs
│   ├── admission_report.rs
│   ├── retirement_report.rs
│   ├── succession_report.rs
│   ├── reconstitution_report.rs
│   └── ownership_change_report.rs
│
├── dissolution/
│   ├── mod.rs
│   ├── realisation_report.rs
│   ├── creditor_settlement_report.rs
│   ├── partner_distribution_report.rs
│   ├── unresolved_obligations.rs
│   └── final_dissolution_report.rs
│
└── groups/
    ├── mod.rs
    ├── group_member_report.rs
    ├── contribution_report.rs
    ├── outstanding_contributions.rs
    ├── pool_position.rs
    ├── cycle_report.rs
    ├── payout_schedule.rs
    └── group_performance.rs
```

Reports shall support historical snapshots, arbitrary reporting periods, multiple currencies and authorised multi-entity views.

General financial statements shall be obtained from Accounting rather than independently reconstructed.

### PART XXVIII — DOCUMENTS

### 46\. Partnership document integration

```text
src/documents/
├── mod.rs
├── partnership_deed_binding.rs
├── partnership_agreement_binding.rs
├── amendment_binding.rs
├── admission_agreement_binding.rs
├── retirement_agreement_binding.rs
├── buyout_agreement_binding.rs
├── capital_call_notice.rs
├── contribution_confirmation.rs
├── partner_statement_binding.rs
├── profit_allocation_notice.rs
├── settlement_agreement_binding.rs
├── succession_document_binding.rs
├── joint_venture_agreement_binding.rs
├── dissolution_agreement_binding.rs
├── group_constitution_binding.rs
├── group_contribution_receipt.rs
├── payout_confirmation_binding.rs
└── document_verification_binding.rs
```

The Partnerships crate owns document semantics and domain information.

Documents owns rendering, general document lifecycle, document formats and storage.

### PART XXIX — SECURITY AND PRIVACY

### 47\. Security integration

```text
src/security/
├── mod.rs
├── actor_context_binding.rs
├── organisation_scope_binding.rs
├── book_scope_binding.rs
├── partner_access_binding.rs
├── agreement_access_binding.rs
├── contribution_access_binding.rs
├── entitlement_access_binding.rs
├── settlement_access_binding.rs
├── group_access_binding.rs
├── approval_binding.rs
├── segregation_of_duties.rs
├── confidential_information_guard.rs
├── export_authorisation.rs
└── security_evidence.rs
```

### 48\. Fraud and misuse evidence

```text
src/fraud_evidence/
├── mod.rs
├── unauthorised_agreement_change.rs
├── duplicate_contribution_signal.rs
├── inflated_capital_signal.rs
├── unauthorised_drawing_signal.rs
├── conflicting_profit_ratio_signal.rs
├── unsupported_goodwill_signal.rs
├── duplicate_settlement_signal.rs
├── unauthorised_payout_signal.rs
├── group_pool_discrepancy.rs
├── related_party_signal.rs
├── risk_escalation_binding.rs
└── incident_binding.rs
```

Partnerships shall produce domain-specific evidence. Security and Risk shall own authoritative enforcement and risk decisions.

### PART XXX — OFFLINE-FIRST OPERATIONS

### 49\. Offline subsystem

```text
src/offline/
├── mod.rs
├── offline_context.rs
├── local_agreement_draft.rs
├── local_partner_registration.rs
├── local_contribution_record.rs
├── local_group_contribution.rs
├── local_drawing_request.rs
├── local_settlement_evidence.rs
├── cached_agreement_version.rs
├── cached_authority_binding.rs
├── provisional_operation.rs
├── deferred_accounting_binding.rs
├── synchronisation_binding.rs
└── offline_reconciliation.rs
```

| Operation                          | Offline support                               |
| ---------------------------------- | --------------------------------------------- |
| Draft partnership agreements       | Yes                                           |
| Record contribution evidence       | Yes                                           |
| Record group contributions         | Yes                                           |
| Calculate provisional entitlements | Yes                                           |
| View locally available reports     | Yes                                           |
| Approve agreement changes          | Within valid delegated authority              |
| Finalise shared payout entitlement | Only with sufficient authoritative state      |
| Confirm external transfers         | Requires authoritative evidence               |
| Synchronise across devices         | When permitted connectivity becomes available |

A device must not represent an unconfirmed external payment as completed.

### PART XXXI — DISTRIBUTED OPERATIONS

### 50\. Distributed partnership contracts

```text
src/distributed/
├── mod.rs
├── distributed_context.rs
├── partnership_authority_scope.rs
├── partner_authority_binding.rs
├── agreement_version_binding.rs
├── distributed_contribution_reference.rs
├── contribution_reservation.rs
├── settlement_reservation.rs
├── payout_authority.rs
├── delegated_operation.rs
├── partition_context.rs
├── conflicting_amendment.rs
├── duplicate_operation_detection.rs
├── cross_entity_reconciliation.rs
└── federation_binding.rs
```

International partnership or savings group

Shared contractual arrangements

Africa

Partners

Europe

Partners

Asia

Partners

Americas

Partners

Participants may operate independently, subject to authorised shared agreements, financial consistency requirements and applicable jurisdictional policies.

Partnerships must not implement distributed consensus, replication, network transport or a distributed ledger.

### PART XXXII — CONCURRENCY

### 51\. Domain concurrency invariants

```text
src/concurrency/
├── mod.rs
├── operation_identity.rs
├── expected_version.rs
├── agreement_amendment_guard.rs
├── partner_admission_guard.rs
├── contribution_identity_guard.rs
├── capital_commitment_guard.rs
├── appropriation_guard.rs
├── partner_withdrawal_guard.rs
├── settlement_guard.rs
├── dissolution_guard.rs
├── group_membership_guard.rs
├── group_contribution_guard.rs
├── group_cycle_guard.rs
├── payout_entitlement_guard.rs
├── conflict_classification.rs
└── reconciliation_binding.rs
```

| Concurrent operation              | Required guarantee                       |
| --------------------------------- | ---------------------------------------- |
| Two partner admissions            | Neither valid admission is silently lost |
| Simultaneous agreement amendments | Version-consistent outcomes              |
| Multiple contributions            | No lost or duplicated financial effects  |
| Concurrent profit appropriations  | No duplicate appropriation               |
| Simultaneous partner withdrawals  | No unauthorised excess entitlement       |
| Multiple settlement requests      | No duplicate settlement                  |
| Concurrent group contributions    | Pool remains reconciled                  |
| Simultaneous cycle advancement    | No skipped or duplicated cycle           |
| Multiple payout requests          | No duplicate payout entitlement          |
| Independent partnerships          | No unnecessary global serialization      |

Runtime shall manage execution concurrency. Database adapters shall provide the necessary isolation and atomic persistence. Partnerships shall define the business invariants.

### PART XXXIII — RESILIENCE AND RECOVERY

### 52\. Recovery subsystem

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── interrupted_agreement_change.rs
├── interrupted_partner_admission.rs
├── interrupted_contribution.rs
├── interrupted_appropriation.rs
├── interrupted_retirement.rs
├── interrupted_settlement.rs
├── interrupted_revaluation.rs
├── interrupted_dissolution.rs
├── interrupted_group_cycle.rs
├── interrupted_group_payout.rs
├── uncertain_accounting_outcome.rs
├── duplicate_operation_detection.rs
├── reconciliation_plan.rs
├── recovery_verification.rs
└── recovery_evidence.rs
```

### 53\. Required failure handling

| Failure                          | Required behaviour                          |
| -------------------------------- | ------------------------------------------- |
| Power outage during contribution | Recover committed state or safely resume    |
| Accounting timeout               | Preserve uncertain outcome and reconcile    |
| Repeated settlement request      | Prevent duplicate effects                   |
| Failed agreement amendment       | Preserve previous effective agreement       |
| Interrupted dissolution          | Resume from verified progress               |
| Network partition                | Preserve valid local authority              |
| Concurrent payout conflict       | Prevent conflicting settlement entitlement  |
| Storage exhaustion               | Prevent false success responses             |
| Invalid stored monetary value    | Reject or quarantine                        |
| Failed software upgrade          | Preserve agreements and historical evidence |
| Failure in another organisation  | Contain the affected fault domain           |

### PART XXXIV — POLICY CONFIGURATION

### 54\. Configurable policies

```text
src/policies/
├── mod.rs
├── partnership_policy.rs
├── policy_registry.rs
├── policy_version.rs
├── policy_resolution.rs
├── policy_validation.rs
│
├── agreements/
│   ├── mod.rs
│   ├── formation_policy.rs
│   ├── amendment_policy.rs
│   ├── consent_policy.rs
│   └── agreement_precedence.rs
│
├── partners/
│   ├── mod.rs
│   ├── admission_policy.rs
│   ├── retirement_policy.rs
│   ├── succession_policy.rs
│   └── transfer_policy.rs
│
├── financial/
│   ├── mod.rs
│   ├── contribution_policy.rs
│   ├── appropriation_policy.rs
│   ├── drawings_policy.rs
│   ├── goodwill_policy.rs
│   └── settlement_policy.rs
│
└── groups/
    ├── mod.rs
    ├── membership_policy.rs
    ├── contribution_policy.rs
    ├── recurrence_policy.rs
    ├── payout_policy.rs
    └── default_policy.rs
```

The following shall not be arbitrarily hardcoded:

* Maximum number of partners.

* Maximum number of group members.

* Maximum capital amount.

* Maximum contribution amount.

* Contribution frequency.

* Profit-sharing method.

* Voting thresholds.

* Partner classifications.

* Settlement instalments.

* Reporting periods.

* Supported jurisdictions.

Configurable resource and security limits shall still be enforced.

### PART XXXV — OPERATIONAL INTELLIGENCE

### 55\. Partnership domain signals

```text
src/signals/
├── mod.rs
├── capital_commitment_signal.rs
├── contribution_default_signal.rs
├── capital_deficiency_signal.rs
├── excessive_drawing_signal.rs
├── declining_profit_entitlement.rs
├── agreement_expiry_signal.rs
├── unresolved_amendment_signal.rs
├── retirement_obligation_signal.rs
├── settlement_overdue_signal.rs
├── group_contribution_signal.rs
├── group_pool_discrepancy.rs
├── payout_funding_gap.rs
├── dissolution_progress_signal.rs
└── intelligence_binding.rs
```

These signals shall allow Vimbai Intelligence to identify partnership-specific problems without duplicating its intelligence engine.

### PART XXXVI — EVENTS AND QUERIES

### 56\. Domain events

```text
src/events/
├── mod.rs
├── partnership_event.rs
├── partnership_formed.rs
├── agreement_activated.rs
├── agreement_amended.rs
├── partner_admitted.rs
├── partner_retired.rs
├── partner_death_recorded.rs
├── participation_transferred.rs
├── capital_committed.rs
├── contribution_confirmed.rs
├── profit_appropriated.rs
├── loss_appropriated.rs
├── drawing_recorded.rs
├── revaluation_completed.rs
├── settlement_confirmed.rs
├── partnership_reconstituted.rs
├── dissolution_started.rs
├── dissolution_completed.rs
├── group_created.rs
├── group_member_added.rs
├── group_contribution_recorded.rs
├── group_cycle_completed.rs
├── group_payout_confirmed.rs
└── publication_binding.rs
```

The platform Events component shall own event transport, delivery and subscription infrastructure.

### 57\. Query subsystem

```text
src/queries/
├── mod.rs
├── partnership_lookup.rs
├── agreement_lookup.rs
├── effective_agreement.rs
├── partner_lookup.rs
├── partner_history.rs
├── contribution_lookup.rs
├── outstanding_commitments.rs
├── entitlement_lookup.rs
├── appropriation_history.rs
├── settlement_lookup.rs
├── dissolution_lookup.rs
├── group_lookup.rs
├── group_membership_lookup.rs
├── group_contribution_history.rs
├── group_payout_schedule.rs
├── historical_snapshot.rs
├── pagination_binding.rs
└── streaming_query.rs
```

All fixed 2,000-record retrieval limits must be replaced with appropriate query contracts.

### PART XXXVII — COMPLIANCE AND AUDIT

### 58\. Compliance integration

```text
src/compliance/
├── mod.rs
├── partnership_registration_binding.rs
├── partner_eligibility_binding.rs
├── beneficial_ownership_binding.rs
├── regulatory_disclosure_binding.rs
├── professional_requirement_binding.rs
├── contractual_compliance.rs
├── cross_border_binding.rs
├── dissolution_requirement_binding.rs
└── compliance_evidence.rs
```

### 59\. Audit integration

```text
src/audit/
├── mod.rs
├── agreement_evidence.rs
├── partner_evidence.rs
├── contribution_evidence.rs
├── appropriation_evidence.rs
├── drawing_evidence.rs
├── goodwill_evidence.rs
├── revaluation_evidence.rs
├── settlement_evidence.rs
├── dissolution_evidence.rs
├── group_contribution_evidence.rs
├── group_payout_evidence.rs
└── audit_binding.rs
```

Partnerships shall expose verifiable evidence without becoming an independent audit engine.

### PART XXXVIII — IMPORT, EXPORT AND MIGRATION

### 60\. Import subsystem

```text
src/import/
├── mod.rs
├── import_request.rs
├── source_mapping.rs
├── agreement_mapping.rs
├── partner_mapping.rs
├── capital_commitment_mapping.rs
├── contribution_mapping.rs
├── appropriation_mapping.rs
├── settlement_mapping.rs
├── group_mapping.rs
├── group_member_mapping.rs
├── document_extraction_binding.rs
├── duplicate_detection.rs
├── import_preview.rs
├── import_validation.rs
└── import_reconciliation.rs
```

### 61\. Export subsystem

```text
src/export/
├── mod.rs
├── export_request.rs
├── export_scope.rs
├── agreement_export.rs
├── partner_register_export.rs
├── contribution_export.rs
├── appropriation_export.rs
├── settlement_export.rs
├── dissolution_export.rs
├── group_export.rs
├── regulatory_export_binding.rs
├── redaction_binding.rs
└── export_receipt.rs
```

### 62\. Legacy migration

```text
src/migration/
├── mod.rs
├── legacy_agreement.rs
├── legacy_partner.rs
├── legacy_capital_amount.rs
├── legacy_admission.rs
├── legacy_retirement.rs
├── legacy_death_record.rs
├── legacy_settlement.rs
├── legacy_revaluation.rs
├── legacy_goodwill.rs
├── legacy_dissolution.rs
├── legacy_group.rs
├── legacy_group_member.rs
├── legacy_group_contribution.rs
├── legacy_group_pool.rs
├── legacy_group_cycle.rs
├── legacy_group_payout.rs
├── legacy_npo_partnership_binding.rs
├── financial_reconciliation.rs
├── migration_validation.rs
└── migration_receipt.rs
```

The migration must also reconcile partnership-related functionality identified previously in the NPO crate, including partner registers, partner drawings and capital-account reporting.

There must be only one authoritative implementation of each responsibility.

### 63\. Existing source migration mapping

| Existing function   | Target location                |
| ------------------- | ------------------------------ |
| create_agreement()  | agreement/formation/           |
| update_agreement()  | agreement/amendments/          |
| agreement_summary() | agreement/agreement_summary.rs |
| add_partner()       | changes/admission/             |
| admit()             | changes/admission/             |
| retire()            | changes/retirement/            |
| record_death()      | changes/death/                 |
| settle_change()     | settlements/execution/         |
| dissolve()          | dissolution/                   |
| revalue()           | revaluation/                   |
| total_capital()     | figures/contribution_total.rs  |
| group_pool_after()  | groups/pool/                   |
| create_group()      | groups/group_registry.rs       |
| add_member()        | groups/members/                |
| contribute()        | groups/contributions/          |
| advance_cycle()     | groups/cycles/                 |
| list_payouts()      | groups/payouts/                |

The existing public modules may remain as compatibility façades until their consumers are migrated.

### PART XXXIX — SCALABILITY

### 64\. Workload contracts

```text
src/workloads/
├── mod.rs
├── workload_descriptor.rs
├── bulk_partner_import.rs
├── bulk_agreement_import.rs
├── bulk_contribution_processing.rs
├── profit_appropriation_workload.rs
├── partner_settlement_workload.rs
├── dissolution_workload.rs
├── group_contribution_workload.rs
├── group_cycle_workload.rs
├── group_payout_workload.rs
├── historical_reporting_workload.rs
├── reconciliation_workload.rs
├── streaming_contract.rs
├── partitioning_contract.rs
├── cancellation_contract.rs
└── resource_requirements.rs
```

### Supported deployment scale

Two-person partnership

Offline agreement, contributions and profit allocation

Family or community group

Shared savings, contribution cycles and payout records

Small business partnership

Capital, drawings, profit and partner changes

Large professional partnership

Thousands of partners and complex entitlement policies

International partnership

Multi-jurisdiction operations and distributed reporting

Global partnership infrastructure

Independent organisations and federated deployment

The crate shall scale according to available hardware, storage, runtime capacity and verified financial consistency guarantees.

### PART XL — MACHINE-READABLE CONTRACTS

### 65\. Contract directory

```text
partnerships/contracts/
├── partnership.schema.json
├── agreement.schema.json
├── agreement-clause.schema.json
├── agreement-amendment.schema.json
├── partner.schema.json
├── participation.schema.json
├── partner-rights.schema.json
├── partner-obligations.schema.json
├── capital-commitment.schema.json
├── contribution.schema.json
├── profit-sharing.schema.json
├── loss-sharing.schema.json
├── appropriation.schema.json
├── drawing.schema.json
├── partner-loan-binding.schema.json
├── admission.schema.json
├── retirement.schema.json
├── succession.schema.json
├── participation-transfer.schema.json
├── revaluation.schema.json
├── goodwill-treatment.schema.json
├── settlement.schema.json
├── dissolution.schema.json
├── realisation.schema.json
├── residual-distribution.schema.json
├── joint-venture.schema.json
├── savings-group.schema.json
├── group-member.schema.json
├── group-contribution.schema.json
├── group-cycle.schema.json
├── group-payout.schema.json
├── governance-decision.schema.json
├── dispute.schema.json
├── accounting-binding.schema.json
├── reconciliation-result.schema.json
├── operation-outcome.schema.json
└── partnership-event.schema.json
```

Each contract must specify validation, versioning, scope, authorisation, monetary representation, provenance and failure semantics.

### PART XLI — TESTING AND VERIFICATION

### 66\. Test directory

```text
partnerships/tests/
├── conformance/
├── integration/
├── agreements/
├── partners/
├── contributions/
├── capital/
├── appropriation/
├── drawings/
├── partner_loans/
├── admissions/
├── retirements/
├── succession/
├── transfers/
├── revaluation/
├── goodwill/
├── settlements/
├── dissolution/
├── insolvency/
├── joint_ventures/
├── groups/
├── governance/
├── disputes/
├── accounting/
├── reporting/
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

### 67\. Benchmark directory

```text
partnerships/benches/
├── agreement_lookup.rs
├── partner_lookup.rs
├── contribution_processing.rs
├── ratio_validation.rs
├── profit_appropriation.rs
├── goodwill_allocation.rs
├── partner_settlement.rs
├── dissolution_calculation.rs
├── group_contribution.rs
├── group_pool_reconciliation.rs
├── group_cycle_processing.rs
├── concurrent_payouts.rs
├── historical_reporting.rs
└── bulk_import.rs
```

### 68\. Mandatory production acceptance criteria

| Scenario                           | Required outcome                                |
| ---------------------------------- | ----------------------------------------------- |
| Invalid contribution amount        | Explicit validation failure                     |
| Caller-supplied total capital      | Not accepted as authoritative                   |
| Duplicate partner admission        | No duplicate participation                      |
| Concurrent partner admissions      | No lost updates                                 |
| Invalid profit-sharing arrangement | Rejected or formally resolved                   |
| Profit appropriation               | Allocated total reconciles exactly              |
| Loss appropriation                 | Applicable contractual obligations preserved    |
| Historical agreement amendment     | Previous version preserved                      |
| Unauthorised amendment             | Rejected                                        |
| Partner retirement                 | Entitlement derived from authoritative evidence |
| Partner death                      | Agreement and estate rights respected           |
| Goodwill recognition               | Accounting policy respected                     |
| Repeated settlement                | No duplicate financial effects                  |
| Partial settlement                 | Outstanding amount remains accurate             |
| Incomplete dissolution             | Not falsely marked completed                    |
| Creditor settlement                | Reconciles against authoritative obligations    |
| Insolvent partner                  | Applicable deficiency policy enforced           |
| Group contribution                 | Member and cycle validated                      |
| Group payout                       | Entitlement and settlement evidence verified    |
| Concurrent group payouts           | No duplicate or unauthorised entitlement        |
| Power loss                         | Committed state recoverable                     |
| Network partition                  | Valid authority preserved                       |
| Historical reporting               | Reproducible                                    |
| Large partner register             | No silent record truncation                     |
| Cross-organisation access          | Prevented                                       |
| Ledger integration                 | No competing financial ledger                   |
| Rust safety                        | No unsafe code                                  |

### PART XLII — FUNDAMENTAL GUARANTEES

### 69\. Required guarantees

| Guarantee       | Partnership interpretation                             |
| --------------- | ------------------------------------------------------ |
| Atomicity       | Contractual transitions remain consistent              |
| Consistency     | Agreements, contributions and entitlements reconcile   |
| Isolation       | Independent partnerships remain protected              |
| Durability      | Committed records survive interruptions                |
| Immutability    | Historical agreements and evidence remain preserved    |
| Determinism     | Equivalent inputs produce equivalent allocations       |
| Idempotency     | Repeated operations do not duplicate financial effects |
| Traceability    | Every entitlement traces to its governing terms        |
| Recoverability  | Interrupted operations reconcile safely                |
| Confidentiality | Sensitive partner information remains protected        |
| Accountability  | Partner decisions and obligations remain verifiable    |
| Reproducibility | Historical calculations can be reconstructed           |

These guarantees require end-to-end verification with Accounting, Equity, Ledger Core, Runtime and Storage.

### PART XLIII — DOCUMENTATION

### 70\. Documentation structure

```text
partnerships/docs/
├── architecture/
│   ├── overview.md
│   ├── domain-boundaries.md
│   ├── agreement-model.md
│   ├── partner-model.md
│   ├── contribution-model.md
│   ├── capital-integration.md
│   ├── appropriation-model.md
│   ├── reconstitution-model.md
│   ├── goodwill-model.md
│   ├── settlement-model.md
│   ├── dissolution-model.md
│   ├── joint-venture-model.md
│   ├── savings-group-model.md
│   ├── accounting-integration.md
│   ├── security-model.md
│   ├── concurrency-model.md
│   ├── offline-model.md
│   └── distributed-model.md
├── subsystems/
├── files/
├── contracts/
├── policies/
├── standards/
├── migration/
├── operations/
└── verification/
```

### 71\. Independent per-file design contracts

Every implementation file shall have a corresponding independently verifiable design specification containing:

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

The exact documentation format must be reconciled with the applicable repository `AGENTS.md` requirements.

### PART XLIV — CONSOLIDATED TARGET STRUCTURE

### 72\. Complete crate overview

```text
rust/crates/domains/partnerships/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── PARTNERSHIPS-DESIGN.md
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
│   ├── registry/
│   ├── agreement/
│   ├── partners/
│   ├── contributions/
│   ├── capital/
│   ├── appropriation/
│   ├── drawings/
│   ├── partner_loans/
│   ├── changes/
│   ├── transfers/
│   ├── succession/
│   ├── revaluation/
│   ├── goodwill/
│   ├── settlements/
│   ├── dissolution/
│   ├── reconstitution/
│   ├── joint_ventures/
│   ├── groups/
│   ├── governance/
│   ├── disputes/
│   ├── defaults/
│   ├── accounting/
│   ├── figures/
│   ├── taxation/
│   ├── jurisdiction/
│   ├── reporting/
│   ├── documents/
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
│   ├── compliance/
│   ├── audit/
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

The nested directory structure is a proposed decomposition. Closely related files may be consolidated where separate files would create unnecessary fragmentation, but responsibilities and invariants must remain explicit.

### PART XLV — IMPLEMENTATION ROADMAP

### 73\. Dependency-first implementation

* Repository reconciliation — Inspect all consumers, neighbouring crates, storage contracts and governance requirements.

* Foundation — Introduce typed partnership models, identifiers, monetary validation and scoped contracts.

* Agreement correctness — Implement versioned agreements, consent and protected amendments.

* Partner management — Establish authoritative contractual participation and entitlement rules.

* Capital integration — Separate commitments from recognised financial capital.

* Profit appropriation — Implement deterministic contractual allocations and reconciliation.

* Partner changes — Strengthen admissions, retirements, deaths and succession.

* Revaluation and goodwill — Integrate authoritative valuation and accounting treatment.

* Settlements — Eliminate duplicate settlement effects and implement complete settlement lifecycles.

* Dissolution — Implement progressive realisation, obligation settlement and final reconciliation.

* Joint ventures — Establish participation and contractual entitlement management.

* Savings groups — Strengthen contribution schedules, cycles, pools and payout entitlements.

* Continuous reporting — Integrate authoritative financial and contractual reporting.

* Distributed and offline operations — Verify delegated authority and synchronisation contracts.

* Concurrency and resilience — Verify simultaneous operations, interruptions and recovery.

* Migration and production assurance — Preserve existing records, remove duplication and complete conformance testing.

### PART XLVI — ULTIMATE CHARACTERISTICS

### 74\. Target capabilities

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

Versioned agreements

Partner lifecycle management

Capital commitments

Profit appropriation

Loss appropriation

Goodwill allocation

Partner succession

Partnership reconstitution

Dissolution management

Joint ventures

Community savings groups

Continuous reporting

Privacy-first

Zero-trust integration

Auditable

Resource-aware

Database-neutral

Extensible

Interoperable

Backward-compatible

Safe Rust

### PART XLVII — FINAL ASSESSMENT

### 75\. Repository verification status

| Requirement                           | Status                  |
| ------------------------------------- | ----------------------- |
| Existing Partnerships directory       | Verified                |
| Package manifest                      | Verified                |
| lib.rs                                | Retrieved               |
| agreement.rs                          | Retrieved and inspected |
| changes.rs                            | Retrieved               |
| dissolution.rs                        | Retrieved               |
| figures.rs                            | Retrieved               |
| groups.rs                             | Retrieved               |
| revaluation.rs                        | Retrieved               |
| Existing function inventory           | Inspected               |
| Existing financial limitations        | Identified              |
| Expanded target architecture          | Specified               |
| Cross-crate ownership reconciliation  | Outstanding             |
| Independent per-file design contracts | Outstanding             |
| Implementation                        | Not performed           |
| Compilation and testing               | Not performed           |
| D4 freeze                             | Outstanding             |

### 76\. Architectural conclusion

Vimbai Partnerships shall become a comprehensive contractual participation, partner entitlement, economic collaboration and partnership lifecycle engine.

Its relationship with the rest of Vimbai must remain clear.

| Question                                            | Authoritative component              |
| --------------------------------------------------- | ------------------------------------ |
| Who participates in the partnership?                | Partnerships                         |
| What terms govern participation?                    | Partnerships                         |
| How should profits be contractually shared?         | Partnerships                         |
| What is a retiring partner entitled to?             | Partnerships                         |
| What is a savings-group member entitled to receive? | Partnerships                         |
| What is the authoritative capital balance?          | Equity and Accounting                |
| How should assets be valued?                        | Assets                               |
| How should transactions be recognised?              | Accounting                           |
| How are external settlements evidenced?             | Treasury and applicable integrations |
| How is financial integrity guaranteed?              | Ledger Core                          |
| How are concurrent operations executed?             | Runtime                              |
| How are distributed records synchronised?           | Offline Sync                         |

Partnerships owns the contractual economic relationships. Equity owns the financial capital representation. Accounting owns financial recognition. Ledger Core owns financial transaction integrity.



# Ownership

This file owns partner agreement, capital and winding-up evidence.

# Does not own

This file does not own external disbursement or neighboring authority.

# Invariants

Revision 53 source observation at 2187ba166dcc (blob 9e2639900ee7638cbe18227540c8ce3298f9aca3): Compiled crate contains agreement, changes, revaluation, groups and dissolution.

Proposed protected behavior: Use dated agreement cut and freeze causal movements; payable settlement not implied by approved terms.

Revision 35 source observation at 2187ba166dcc (blob 9e2639900ee7638cbe18227540c8ce3298f9aca3): The pinned service stores agreements, partner changes, revaluations, groups and dissolution reports; their statuses do not independently prove legal or financial outcomes.
Proposed protected behavior: Freeze approved agreement and effective partner scope. Separate contributions, drawings, economic interests, settlement liabilities and actual external receipts. Dissolution cannot qualify without independently verified assets, creditor dispositions, partner rights and final reconciliation; preserve unresolved positions without pretending completion.

Observed pinned source `rust/crates/domains/partnerships/src/agreement.rs:71` (`pub fn list_agreements(`): The partnership owner provides listing of agreement records as a separate function from agreement creation or update.

Reconciliation rule: Keep agreement identity, recorded edition and review status independently visible in administrative agreement listings, without presuming acceptance or execution from a stored draft.

# Integration

```text
authorized partner and financial evidence
   ↓
scoped partnership or accounting authority
   ↓
authorized readers and financial consumers
```

# Scalability

No semantic limit is imposed on eligible participants, effects or exact amount precision. Set per-scope resource budgets.

# Determinism

Freeze approved revisions and deterministic ordering at the entitled cut.

# Resource safety

Use Safe Rust with native bounded work. Never delete committed evidence to recover capacity.

# Errors

Distinguish missing, refused, conflict and unknown effect.

# Serialization

Separate holder/control scope, precise decimal amount with currency, ownership revision, source cut and typed owner receipt.

Store exact money, ratio basis and currency and immutable instrument, agreement, contributor, creditor and settlement IDs.

# Testing

File-specific proposed acceptance (NotRun): List two mock agreements with same title and different IDs, one draft without approval evidence and one with accepted edition; retain both IDs and distinct review states.

Proposed acceptance IDs GCX04, GCX07, GCX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs PT01, PT02, PT03, PT04, PT05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]


## Revision 35: protected partnership settlement and closure

1. Bind organizational scope, signed agreement edition, effective date and
   distinct partner and representative identities. Freeze contribution terms,
   current and capital basis, eligible allocations and approved treatment in
   an immutable event. An admission or retirement record cannot prove that
   consideration moved or grant a partner Book access.
2. Compare partner capital and ratio versions to the authorized opening cut.
   Allocate signed profit or loss with exact rational proportions and keep
   rounding remainder visible under approved deterministic ordering. Never
   reallocate a historical report after an agreement amendment.
3. In winding up, enumerate the full scoped assets, liabilities and partner
   claims. Partition amounts into expected, independently observed,
   approved application, disputed and remaining. For example a USD40
   creditor claim with missing payment evidence remains USD40 open; an
   independently verified USD10 application leaves USD30, not zero.
4. Bind the original immutable operation key and payload digest to each
   approved recognition or settlement. Apply only unused actual source
   capacity and verify the owner’s receipt before publishing. On timeout
   query original identity; missing view state cannot establish no effect.
   Replacing a compatibility projection never creates another journal,
   external transfer or change in entitlement.
5. Only authorized closure with reconciled positions and covered evidence
   can promote a completed winding-up edition. Hold unresolved claims and
   report partial cuts. Provide no proof of dissolution law or external
   filing solely from this design. For community cycles, advancing the
   counter does not imply a payout or remove unresolved contributions.


### Revision 78: Participation, creditor reconciliation and final distribution

**Status:** planned; FS78 acceptance cases NotRun. Preserve prior records and routes. When creating planned directories named agreement, changes or dissolution, avoid registering flat and directory roots of the same name simultaneously. Preserve public exports or use explicit nested module paths during migration.

1. Bind reports and plans to an exact Book, participation timeline, agreement revision, currency and declared cut. Economic rights do not grant Book access and an approved change does not prove contribution or settlement. Separate promised, observed, confirmed, applied, posted and disputed. Capital positions come only from the authoritative accounting provider.
2. For creditor settlement, reserve original operation key, material digest, claim and separately qualified receipt. Distinguish omitted paid (unknown), actual applied zero, partial and full. In one durability unit, record accepted evidence keyed by economic identity, reduce the exact native residual, store immutable application and durable outcome. When receipt is uncertain, query the original key. Treat no backend guarantee as unsupported, not blank approval.
3. For distribution, require independently reconciled assets and creditors. Observe proceeds and posting separately from sale confirmation and physical handoff. Keep unresolved liabilities and insufficient liquidity visible. Split exact native amounts under versioned governing priority and rounding policy with stable tie-breakers, conserving every smallest unit. An unresolved creditor or unverified sale prevents final distribution. No payout is executed by the design.
4. Migrate as additive versions, verify identity/purpose mappings and access before enabling qualified writes, preserve legacy results but label them. Record signed-off closure evidence separately from generation, publication and archival. Archive must not reacquire write permissions after restore.

## Rev165: Partnerships file-level implementation readiness

The pinned map contains 1,105 Rust paths. This overlay adds the remaining 990 colocated contracts and preserves original source and design content. [Acceptance and compatibility](PARTNERSHIPS-ACCEPTANCE-165.md) documents the qualified boundary; new acceptance is NotRun. Legacy implementation remains unchanged. No source or workflow changed.
