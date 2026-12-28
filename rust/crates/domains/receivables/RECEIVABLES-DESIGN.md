**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI RECEIVABLES

### Comprehensive domain architecture and engineering design specification

| Specification           | Definition                                                                                                          |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------- |
| Target directory        | rust/crates/domains/receivables/                                                                                    |
| Existing package        | vimbai_service_receivables                                                                                          |
| Target readiness        | D4 — implementation readiness                                                                                       |
| Implementation language | Safe Rust                                                                                                           |
| Architecture            | Offline-first, distributed, federated, sovereign and resilient                                                      |
| Domain responsibility   | Receivables, debtor obligations, credit administration, settlement allocation, impairment, collections and recovery |
| Financial authority     | Ledger Core                                                                                                         |
| Monetary representation | vimbai_common::Money                                                                                                |
| Money custody           | Prohibited                                                                                                          |
| Implementation strategy | Expand and strengthen the existing crate                                                                            |
| Intended scale          | Individuals through multinational organisations and governments                                                     |

### PART I — ACTUAL REPOSITORY VERIFICATION

### 1\. Existing repository structure

I accessed the actual Vimbai repository through the Repository Manager.

Verified commit:

`b0653bb767105c98ad543110ab81a63cb741955c`

[View the verified Receivables crate](https://github.com/Benwellonedge28/Vimbai/tree/b0653bb767105c98ad543110ab81a63cb741955c/rust/crates/domains/receivables)

The existing directory contains:

```text
rust/crates/domains/receivables/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── bad_debts.rs
    ├── doubtful.rs
    ├── provision.rs
    ├── rates.rs
    └── sales_ledger.rs
```

Existing Rust source

### 56,178 bytes

provision.rs

16,034 bytes

doubtful.rs

14,457 bytes

sales_ledger.rs

10,837 bytes

bad_debts.rs

10,578 bytes

rates.rs

3,149 bytes

lib.rs

1,123 bytes

### 2\. Existing package manifest

The actual manifest declares:

```toml
[package]
name = "vimbai_service_receivables"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Receivables services: the sales ledger and its control account, bad debts written off and recovered, and the two provisions against doubtful debts. Every service here owns its own records and shares the store's Book scoping."

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The package name and workspace conventions shall be preserved.

### 3\. Existing functionality

| Existing file   | Responsibility                                                           |
| --------------- | ------------------------------------------------------------------------ |
| sales_ledger.rs | Debtor transactions, debtor balances, control account and reconciliation |
| bad_debts.rs    | Bad debt registration, recovery and recovery summaries                   |
| provision.rs    | Age-based bad debt provisions and adjustment journal records             |
| doubtful.rs     | Debtor risk grading and doubtful debt provisions                         |
| rates.rs        | Shared percentage arithmetic and provision rate resolution               |
| lib.rs          | Public module exports and crate documentation                            |

The crate already provides important receivables functionality. It must be expanded rather than replaced with a separate V2 implementation.

### 4\. Existing strengths

* Safe Rust enforcement.

* Book-scoped persistence.

* Exact decimal monetary arithmetic in major operations.

* Historical debtor transaction records.

* Debtor balance reconstruction.

* Date-based control account queries.

* Bad debt recovery tracking.

* Shared provision percentage arithmetic.

* Existing unit tests preserving historical service behaviour.

### 5\. Critical architectural weaknesses

The inspected implementation contains several issues that must be resolved before production readiness.

| Existing behaviour                                                                       | Required correction                                          |
| ---------------------------------------------------------------------------------------- | ------------------------------------------------------------ |
| Receivables balances derived from independently stored debtor transactions               | Bind financial effects to authoritative Ledger Core receipts |
| Control account calculated from the same debtor records                                  | Reconcile against the actual general ledger control account  |
| Fixed 2,000-record retrieval limits                                                      | Complete indexed queries and pagination                      |
| Fixed ten-transaction recent history                                                     | Configurable presentation pagination                         |
| Unknown transaction types accepted                                                       | Validated movement definitions                               |
| Unknown transaction types can affect stamped balances differently from replayed balances | Consistent typed movement semantics                          |
| Refunds deducted during debtor replay but omitted from control summary                   | Explicit refund accounting semantics                         |
| Reconciliation converts differences to floating point                                    | Exact monetary comparison                                    |
| Differences below one cent treated as reconciled                                         | Distinguish exact reconciliation from approved tolerance     |
| Invalid stored monetary amounts may become zero                                          | Explicit errors and discrepancy handling                     |
| Recovery rejects zero but does not explicitly reject negative amounts                    | Positive amount and reversal validation                      |
| Recovery may exceed the amount written off                                               | Authorised excess-receipt handling                           |
| Recovery journal creation and debt update occur separately                               | Atomic or recoverable coordinated operation                  |
| Recovery checks precede separate writes                                                  | Concurrency and idempotency protection                       |
| Fixed doubtful debt grades and rates                                                     | Versioned policy definitions                                 |
| Unknown risk grades receive a default rate                                               | Explicit policy resolution                                   |
| Invalid dates can result in zero overdue days                                            | Validated date handling                                      |
| Provision arithmetic rounds to two decimal places                                        | Currency-aware precision policies                            |
| Calculation can update debtor records                                                    | Separate preview, assessment and committed state             |

A particularly important issue exists in `sales_ledger.rs`: its control account reconciliation is primarily an internal comparison of two calculations over debtor records. It does not, within the inspected function, independently retrieve the authoritative general ledger control balance.

This must be corrected.

Receivables must become an operational subledger linked to Ledger Core, not an independent competing financial ledger.

### 6\. Additional critical impairment and provision defects

Further inspection of the complete production functions in `provision.rs` and `doubtful.rs` reveals more serious issues.

| Finding                                                                                                 | Required correction                                                  |
| ------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------- |
| Repeating an age-based provision calculation increases stored debtor age again                          | Calculate age from immutable dates and an explicit assessment date   |
| Missing provision policy silently falls back to defaults                                                | Require an explicitly applicable policy                              |
| Journal creation does not pass the selected provision policy into calculation                           | Bind journals to the exact approved assessment                       |
| Caller-supplied total debtors can override calculated totals                                            | Reconcile against authoritative receivable exposure                  |
| Provision opening balance supplied by caller                                                            | Retrieve recognised allowance from Accounting and Ledger Core        |
| Negative provision adjustment produces an unbalanced journal draft                                      | Generate a balanced reversal through Accounting                      |
| Account codes 6300 and 1310 are hardcoded                                                               | Resolve accounts through Ledger Services                             |
| Doubtful debt calculation can downgrade an existing higher grade despite its documented escalation rule | Apply validated risk transition policies                             |
| Caller-supplied provision entries are accepted without complete verification                            | Validate against an approved assessment snapshot                     |
| Doubtful provision creation appears to read a scalar amount as an object field                          | Correct the amount extraction and test nonzero calculated provisions |
| Separate provision registers can represent overlapping exposures                                        | Establish a single authoritative impairment assessment lifecycle     |

The negative-adjustment journal defect is especially important: the existing implementation can generate a credit without a corresponding debit.

These defects must be corrected in the existing implementation. Historical records must be preserved, but historical defects must not become permanent requirements for new operations.

### 7\. Verified neighbouring components

The same repository commit contains:

```text
rust/crates/domains/payables/
├── Cargo.toml
├── PAYABLES-DESIGN.md
└── src/
    ├── expenses.rs
    ├── lib.rs
    └── purchases_ledger.rs

rust/crates/kernel/ledger-services/
├── Cargo.toml
├── LEDGER-SERVICES-DESIGN.md
└── src/
    ├── accounts.rs
    ├── control_account.rs
    ├── double_entry.rs
    ├── integrity.rs
    ├── lib.rs
    └── state_machine.rs
```

Receivables must coordinate with Payables where a counterparty is both a debtor and creditor, without automatically offsetting unrelated obligations.

The existing `ledger-services/src/control_account.rs` must be reconciled with the Receivables control-account design to avoid duplication.

A separate `domains/sales/` directory was not found at the verified commit. Consequently, this design uses sales and commercial-document integration contracts without assuming that a standalone Sales crate already exists.

### 8\. Existing Ledger Services reconciliation boundary

I also inspected the complete `kernel/ledger-services/src/control_account.rs` implementation.

It already provides:

* Control account reconciliation reports.

* Reconciliation discrepancy registration.

* Discrepancy resolution.

* Historical reconciliation snapshots.

* Pending variance summaries.

* Sales ledger, purchases ledger, bills receivable and bills payable classifications.

However, it currently accepts caller-supplied control balances and ledger totals, uses fixed classifications, and has a fixed 2,000-record retrieval limit.

The architectural decision is therefore:

| Component       | Responsibility                                                   |
| --------------- | ---------------------------------------------------------------- |
| Receivables     | Receivable-specific reconciliation evidence and open-item totals |
| Ledger Services | General control-account reconciliation lifecycle                 |
| Ledger Core     | Authoritative committed financial balances                       |

Receivables shall not introduce a second general control-account reconciliation engine.

### PART II — FUNDAMENTAL PURPOSE

### 9\. Universal receivables infrastructure

Vimbai Receivables shall manage the complete lifecycle of amounts owed to individuals, businesses, communities, institutions, governments and international organisations.

It shall support the financial relationship from the creation of an enforceable receivable through recognition, monitoring, settlement, impairment, restructuring, write-off and recovery.

The crate shall support:

* Trade and non-trade receivables.

* Individual and institutional debtors.

* Credit sales and instalment arrangements.

* Partial and advance payments.

* Bills and notes receivable.

* Employee receivables.

* Membership contributions.

* Rent and lease receivables.

* Grant and donation receivables where recognition requirements are satisfied.

* Government and statutory receivables.

* Intercompany receivables.

* Retention receivables.

* Interest and penalties.

* Credit balances and overpayments.

* Disputed receivables.

* Receivable restructuring.

* Expected credit losses.

* Bad debt write-offs and recoveries.

* Factoring and receivable assignment.

* Multi-currency and international receivables.

The architecture shall not assume that every receivable originates from a commercial invoice.

### 10\. Supported users and organisations

Personal

Amounts owed by other individuals

Household

Household advances and obligations

Community

Membership and contribution receivables

Sole trader

Customer credit sales

Companies

Commercial receivables

Nonprofits

Recognisable grants and contributions

Governments

Public-sector receivables

International organisations

Cross-border financial obligations

### PART III — NON-DUPLICATION ARCHITECTURE

### 11\. Authoritative domain boundaries

| Component           | Authoritative responsibility                                            |
| ------------------- | ----------------------------------------------------------------------- |
| Receivables         | Debtor obligations, open items, allocation and receivable lifecycle     |
| Ledger Core         | Financial transaction integrity and committed balances                  |
| Ledger Services     | Account resolution, posting services and control-account reconciliation |
| Accounting          | Recognition, measurement, classification and accounting treatment       |
| Payables            | Creditor obligations                                                    |
| Common              | Money, dates, identifiers and shared primitives                         |
| Calculations        | Reusable mathematical computations                                      |
| Risk                | Credit-risk models and risk assessments                                 |
| Taxation            | Tax calculations and statutory tax treatment                            |
| Banking             | Bank records and banking integration                                    |
| Payments            | Settlement evidence and payment records                                 |
| Treasury            | Liquidity and cash management                                           |
| Finance             | Financial planning and financing decisions                              |
| Investment          | Investment instruments and investment portfolios                        |
| Insurance           | Credit insurance policies and claims                                    |
| Payroll             | Employment-related compensation and deductions                          |
| Identity            | Debtor and counterparty identities                                      |
| Budgeting           | Budgets and budget comparisons                                          |
| Costing             | Cost measurement and allocation                                         |
| Documents           | Document rendering and management                                       |
| Multimodal and OCR+ | Document extraction                                                     |
| Intelligence        | General reasoning and recommendations                                   |
| Security            | Security decisions and enforcement contracts                            |
| RBAC/ABAC           | Access authorisation                                                    |
| Compliance          | Regulatory requirements                                                 |
| Audit               | Independent assurance                                                   |
| Runtime             | Workload execution and resource management                              |
| Database adapters   | Persistence and transaction isolation                                   |
| Synchronisation     | Distributed replication                                                 |
| Application         | Cross-domain orchestration                                              |

Neighbouring components whose implementations have not been exhaustively inspected represent proposed ownership boundaries requiring reconciliation before D4.

### 12\. Architectural relationship

Credit sales

Contracts

Other obligations

### Vimbai Receivables

Debtor and obligation administration

Open-item management

Credit and collection lifecycle

Settlement allocation

Impairment and loss allowances

Write-offs and recoveries

Receivable reconciliation

Accounting

Risk

Taxation

Payments

Payables

Calculations

Ledger Services

Authoritative ledger integration

Ledger Core

Financial transaction integrity

Storage · Security · Runtime · Synchronisation

### 13\. Prohibited responsibilities

Receivables shall not independently implement a general ledger, chart of accounts, double-entry engine, banking network, money transfer service, general credit-risk engine, tax engine, loan origination system, actuarial engine, document rendering engine, identity provider, distributed consensus mechanism or general-purpose accounting system.

### PART IV — ROOT DIRECTORY

### 14\. Proposed root structure

```text
rust/crates/domains/receivables/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── RECEIVABLES-DESIGN.md
├── CHANGELOG.md
├── contracts/
├── policies/
├── profiles/
├── standards/
├── docs/
├── src/
├── tests/
├── benches/
└── examples/
```

All additional files and directories below represent proposed expansions of the verified existing crate.

### PART V — FOUNDATION

### 15\. Foundational types

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── receivable_context.rs
│   ├── organisation_context.rs
│   ├── book_context.rs
│   ├── jurisdiction_context.rs
│   ├── effective_date.rs
│   ├── recording_time.rs
│   ├── version.rs
│   ├── provenance.rs
│   ├── invariants.rs
│   └── validation.rs
│
├── model/
│   ├── mod.rs
│   ├── debtor.rs
│   ├── receivable.rs
│   ├── obligation.rs
│   ├── open_item.rs
│   ├── credit_terms.rs
│   ├── settlement.rs
│   ├── allocation.rs
│   ├── impairment.rs
│   ├── loss_allowance.rs
│   ├── collection_case.rs
│   ├── write_off.rs
│   ├── recovery.rs
│   └── receivable_status.rs
│
└── contracts/
    ├── mod.rs
    ├── commands.rs
    ├── queries.rs
    ├── repository.rs
    ├── identity_provider.rs
    ├── accounting_provider.rs
    ├── ledger_provider.rs
    ├── settlement_provider.rs
    ├── risk_provider.rs
    ├── calculation_provider.rs
    ├── taxation_provider.rs
    ├── policy_provider.rs
    ├── authority_provider.rs
    └── operation_outcome.rs
```

Canonical domain types shall be defined once and reused throughout the crate.

### PART VI — DEBTOR ADMINISTRATION

### 16\. Debtor registry

```text
src/debtors/
├── mod.rs
├── debtor_registry.rs
├── debtor_reference.rs
├── debtor_classification.rs
├── debtor_status.rs
├── debtor_relationship.rs
│
├── profiles/
│   ├── mod.rs
│   ├── debtor_profile.rs
│   ├── identity_binding.rs
│   ├── contact_binding.rs
│   ├── billing_address_binding.rs
│   ├── tax_registration_binding.rs
│   ├── preferred_currency.rs
│   └── profile_history.rs
│
├── classifications/
│   ├── mod.rs
│   ├── individual_debtor.rs
│   ├── commercial_debtor.rs
│   ├── institutional_debtor.rs
│   ├── government_debtor.rs
│   ├── employee_debtor.rs
│   ├── member_debtor.rs
│   ├── related_party_debtor.rs
│   └── custom_classification.rs
│
├── relationships/
│   ├── mod.rs
│   ├── customer_binding.rs
│   ├── guarantor_binding.rs
│   ├── related_party_binding.rs
│   ├── debtor_group.rs
│   ├── joint_debtor.rs
│   └── relationship_history.rs
│
└── lifecycle/
    ├── mod.rs
    ├── registration.rs
    ├── activation.rs
    ├── amendment.rs
    ├── suspension.rs
    ├── restriction.rs
    ├── reactivation.rs
    └── archival.rs
```

Debtors need not have Vimbai login accounts. A private Book must be able to record amounts owed by external individuals without requiring those individuals to register.

Identity owns the underlying economic participant.

Receivables owns the participant's debtor relationship.

### PART VII — RECEIVABLE CLASSIFICATIONS

### 17\. Universal receivable definitions

```text
src/classification/
├── mod.rs
├── receivable_definition.rs
├── receivable_type.rs
├── classification_registry.rs
├── classification_policy.rs
│
├── trade/
│   ├── mod.rs
│   ├── goods_receivable.rs
│   ├── services_receivable.rs
│   ├── instalment_receivable.rs
│   └── retention_receivable.rs
│
├── non_trade/
│   ├── mod.rs
│   ├── employee_receivable.rs
│   ├── advance_receivable.rs
│   ├── deposit_receivable.rs
│   ├── reimbursement_receivable.rs
│   ├── insurance_receivable_binding.rs
│   └── miscellaneous_receivable.rs
│
├── institutional/
│   ├── mod.rs
│   ├── membership_receivable.rs
│   ├── grant_receivable.rs
│   ├── contribution_receivable.rs
│   ├── statutory_receivable.rs
│   ├── government_receivable.rs
│   └── intergovernmental_receivable.rs
│
└── financial/
    ├── mod.rs
    ├── bills_receivable.rs
    ├── notes_receivable.rs
    ├── interest_receivable.rs
    ├── dividend_receivable_binding.rs
    ├── loan_receivable_binding.rs
    └── lease_receivable_binding.rs
```

A classification does not automatically establish accounting recognition.

Accounting determines whether an economic claim qualifies for recognition and how it should be measured.

### PART VIII — RECEIVABLE ORIGINATION

### 18\. Creation of receivable obligations

```text
src/origination/
├── mod.rs
├── origination_request.rs
├── receivable_registration.rs
├── source_reference.rs
├── obligation_identity.rs
├── recognition_eligibility.rs
│
├── sources/
│   ├── mod.rs
│   ├── invoice_binding.rs
│   ├── contract_binding.rs
│   ├── credit_sale_binding.rs
│   ├── service_delivery_binding.rs
│   ├── membership_assessment_binding.rs
│   ├── statutory_assessment_binding.rs
│   ├── loan_obligation_binding.rs
│   └── manual_receivable.rs
│
├── validation/
│   ├── mod.rs
│   ├── debtor_validation.rs
│   ├── source_validation.rs
│   ├── amount_validation.rs
│   ├── currency_validation.rs
│   ├── due_date_validation.rs
│   ├── duplicate_obligation_guard.rs
│   └── recognition_validation.rs
│
└── completion/
    ├── mod.rs
    ├── recognition_request.rs
    ├── recognition_receipt.rs
    ├── open_item_creation.rs
    ├── uncertain_recognition.rs
    └── origination_reconciliation.rs
```

A receivable must have an identifiable economic origin.

The same invoice, contract instalment or statutory assessment must not create duplicate financial obligations.

### PART IX — CREDIT TERMS

### 19\. Credit agreements and payment conditions

```text
src/credit_terms/
├── mod.rs
├── credit_agreement.rs
├── credit_terms.rs
├── terms_registry.rs
├── terms_version.rs
├── terms_effective_date.rs
│
├── payment_terms/
│   ├── mod.rs
│   ├── immediate_payment.rs
│   ├── deferred_payment.rs
│   ├── fixed_due_date.rs
│   ├── end_of_month_terms.rs
│   ├── milestone_terms.rs
│   ├── instalment_terms.rs
│   └── custom_terms.rs
│
├── discounts/
│   ├── mod.rs
│   ├── early_payment_discount.rs
│   ├── settlement_discount.rs
│   ├── discount_eligibility.rs
│   ├── discount_expiry.rs
│   └── discount_calculation_binding.rs
│
└── amendments/
    ├── mod.rs
    ├── terms_revision.rs
    ├── due_date_extension.rs
    ├── payment_plan_revision.rs
    ├── amendment_approval.rs
    └── terms_history.rs
```

No fixed credit period shall be imposed universally.

Credit terms must support effective dates, jurisdictional restrictions, business calendars and individual agreements.

### PART X — CREDIT MANAGEMENT

### 20\. Credit exposure and operational controls

```text
src/credit_management/
├── mod.rs
├── credit_profile.rs
├── credit_policy_binding.rs
├── credit_authority.rs
│
├── limits/
│   ├── mod.rs
│   ├── credit_limit.rs
│   ├── debtor_limit.rs
│   ├── group_limit.rs
│   ├── temporary_limit.rs
│   ├── limit_revision.rs
│   ├── limit_expiry.rs
│   └── limit_approval.rs
│
├── exposure/
│   ├── mod.rs
│   ├── outstanding_exposure.rs
│   ├── committed_exposure.rs
│   ├── pending_exposure.rs
│   ├── contingent_exposure_binding.rs
│   ├── group_exposure.rs
│   ├── available_credit.rs
│   └── exposure_snapshot.rs
│
├── decisions/
│   ├── mod.rs
│   ├── credit_request.rs
│   ├── credit_eligibility.rs
│   ├── risk_assessment_binding.rs
│   ├── credit_decision.rs
│   ├── credit_exception.rs
│   └── decision_evidence.rs
│
└── controls/
    ├── mod.rs
    ├── credit_hold.rs
    ├── credit_release.rs
    ├── exposure_reservation.rs
    ├── reservation_release.rs
    ├── limit_breach.rs
    └── concurrent_credit_guard.rs
```

Risk owns the assessment of creditworthiness. Receivables applies approved credit policies to actual debtor exposure.

### 21\. Credit exposure illustration

### Credit availability

Approved credit limit

Outstanding receivables

Reserved exposure

Proposed credit sale

Credit remaining after proposed sale

### $2,000.00

Proposed exposure

$8,000.00

Within illustrative credit limit.

Actual approval must also satisfy risk, authority and applicable policy requirements.

### PART XI — OPEN-ITEM MANAGEMENT

### 22\. Receivable open items

```text
src/open_items/
├── mod.rs
├── open_item_registry.rs
├── open_item_identity.rs
├── original_amount.rs
├── outstanding_amount.rs
├── due_amount.rs
├── overdue_amount.rs
├── disputed_amount.rs
├── allocated_amount.rs
├── item_version.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── item_creation.rs
│   ├── item_activation.rs
│   ├── partial_settlement.rs
│   ├── full_settlement.rs
│   ├── item_reopening.rs
│   ├── item_cancellation.rs
│   └── item_closure.rs
│
├── schedules/
│   ├── mod.rs
│   ├── instalment_schedule.rs
│   ├── milestone_schedule.rs
│   ├── scheduled_obligation.rs
│   ├── overdue_instalment.rs
│   └── schedule_revision.rs
│
└── projections/
    ├── mod.rs
    ├── debtor_open_items.rs
    ├── current_open_items.rs
    ├── historical_open_items.rs
    ├── committed_snapshot.rs
    └── projection_rebuild.rs
```

Open items provide invoice-level and obligation-level settlement visibility.

They shall not replace the authoritative financial balances in Ledger Core.

### PART XII — SALES LEDGER EXPANSION

### 23\. Expansion of `sales_ledger.rs`

```text
src/sales_ledger/
├── mod.rs
├── debtor_transaction.rs
├── transaction_identity.rs
├── transaction_reference.rs
├── movement_definition.rs
├── movement_registry.rs
│
├── movements/
│   ├── mod.rs
│   ├── invoice_movement.rs
│   ├── debit_note_movement.rs
│   ├── credit_note_movement.rs
│   ├── receipt_movement.rs
│   ├── refund_movement.rs
│   ├── discount_movement.rs
│   ├── write_off_movement.rs
│   ├── recovery_movement.rs
│   ├── reversal_movement.rs
│   └── adjustment_movement.rs
│
├── balances/
│   ├── mod.rs
│   ├── opening_balance.rs
│   ├── debtor_balance.rs
│   ├── closing_balance.rs
│   ├── historical_balance.rs
│   ├── currency_balance.rs
│   └── authoritative_balance_binding.rs
│
└── projections/
    ├── mod.rs
    ├── transaction_projection.rs
    ├── debtor_projection.rs
    ├── movement_summary.rs
    ├── ledger_receipt_binding.rs
    └── projection_verification.rs
```

### 24\. Correct financial movement semantics

| Event                                | Typical effect on gross receivables      |
| ------------------------------------ | ---------------------------------------- |
| Recognised credit sale               | Increase                                 |
| Recognised debit note                | Increase                                 |
| Allocated customer receipt           | Decrease                                 |
| Credit note against outstanding debt | Decrease                                 |
| Approved settlement discount         | Decrease                                 |
| Write-off                            | Decrease                                 |
| Impairment allowance                 | Does not itself reduce gross receivables |
| Receipt reversal                     | Reopens the applicable receivable        |
| Refund of customer credit            | Depends on the underlying obligation     |
| Recovery after write-off             | Separate recovery treatment              |
| Informational memo                   | No financial effect                      |

Refunds must not universally be treated as deductions from debtor balances.

Their financial effect depends on whether the refund relates to an overpayment, credit balance, returned sale or another recognised obligation.

### PART XIII — BILLING INTEGRATION

### 25\. Commercial document relationships

```text
src/billing/
├── mod.rs
├── billing_reference.rs
├── billing_context.rs
├── invoice_receivable_binding.rs
│
├── invoices/
│   ├── mod.rs
│   ├── invoice_reference.rs
│   ├── invoice_recognition.rs
│   ├── invoice_due_date.rs
│   ├── invoice_revision_binding.rs
│   └── invoice_cancellation_binding.rs
│
├── adjustments/
│   ├── mod.rs
│   ├── debit_note_binding.rs
│   ├── credit_note_binding.rs
│   ├── returned_goods_binding.rs
│   ├── billing_error_binding.rs
│   └── adjustment_reconciliation.rs
│
└── recurring/
    ├── mod.rs
    ├── recurring_obligation_binding.rs
    ├── subscription_receivable_binding.rs
    ├── rental_receivable_binding.rs
    └── scheduled_billing_binding.rs
```

Receivables manages the financial obligation created by a billing event.

It does not duplicate inventory, product pricing, revenue recognition or general invoicing functionality.

### PART XIV — RECEIPTS AND SETTLEMENT

### 26\. Receipt administration

```text
src/receipts/
├── mod.rs
├── receipt_reference.rs
├── receipt_context.rs
├── receipt_registration.rs
├── receipt_identity.rs
├── receipt_amount.rs
├── receipt_currency.rs
├── receipt_date.rs
├── payment_evidence_binding.rs
│
├── methods/
│   ├── mod.rs
│   ├── cash_receipt_binding.rs
│   ├── bank_receipt_binding.rs
│   ├── mobile_money_binding.rs
│   ├── cheque_receipt_binding.rs
│   ├── card_receipt_binding.rs
│   └── custom_receipt_binding.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── receipt_pending.rs
│   ├── receipt_confirmation.rs
│   ├── receipt_rejection.rs
│   ├── receipt_reversal.rs
│   └── receipt_reconciliation.rs
│
└── exceptions/
    ├── mod.rs
    ├── unidentified_receipt.rs
    ├── duplicate_receipt.rs
    ├── returned_payment.rs
    ├── dishonoured_cheque.rs
    ├── payment_chargeback.rs
    └── receipt_dispute.rs
```

A promise to pay, payment instruction or unverified payment screenshot must not automatically be treated as settled cash.

### PART XV — SETTLEMENT ALLOCATION

### 27\. Allocation subsystem

```text
src/allocation/
├── mod.rs
├── allocation_request.rs
├── allocation_identity.rs
├── allocation_context.rs
├── allocation_result.rs
├── allocation_policy.rs
│
├── strategies/
│   ├── mod.rs
│   ├── manual_allocation.rs
│   ├── invoice_specific.rs
│   ├── oldest_due_first.rs
│   ├── oldest_invoice_first.rs
│   ├── proportional_allocation.rs
│   ├── priority_allocation.rs
│   └── custom_strategy.rs
│
├── processing/
│   ├── mod.rs
│   ├── single_item_allocation.rs
│   ├── multiple_item_allocation.rs
│   ├── partial_allocation.rs
│   ├── cross_currency_allocation.rs
│   ├── allocation_reservation.rs
│   ├── allocation_commit.rs
│   └── unallocated_receipt.rs
│
├── corrections/
│   ├── mod.rs
│   ├── allocation_reversal.rs
│   ├── allocation_transfer.rs
│   ├── allocation_reassignment.rs
│   └── allocation_history.rs
│
└── verification/
    ├── mod.rs
    ├── receipt_capacity_guard.rs
    ├── open_item_capacity_guard.rs
    ├── currency_validation.rs
    ├── duplicate_allocation_guard.rs
    └── allocation_reconciliation.rs
```

### 28\. Allocation example

A debtor owes three invoices and makes one payment of $900.

Confirmed customer receipt

### $900.00

Invoice 001

$500 of $500 allocated

Fully settled

Invoice 002

$300 of $300 allocated

Fully settled

Invoice 003

$100 of $400 allocated

$300 outstanding

Total allocated

### $900

Remaining receivables

### $300

The same receipt must never be allocated beyond its available amount, including when several devices process allocations concurrently.

### PART XVI — ADVANCES AND CUSTOMER CREDITS

### 29\. Unallocated and excess receipts

```text
src/customer_credits/
├── mod.rs
├── customer_credit_reference.rs
├── credit_balance_binding.rs
├── advance_receipt.rs
├── customer_deposit.rs
├── overpayment.rs
├── unapplied_receipt.rs
├── credit_application.rs
├── credit_transfer.rs
├── refund_request.rs
├── refund_authority_binding.rs
├── refund_confirmation_binding.rs
├── credit_expiry_policy_binding.rs
└── credit_reconciliation.rs
```

Customer advances and overpayments may represent liabilities rather than negative receivable assets.

Accounting determines their classification.

Receivables retains the operational relationship between the debtor, receipt, available credit and subsequent allocation.

### PART XVII — AGEING

### 30\. Receivable ageing engine

```text
src/ageing/
├── mod.rs
├── ageing_context.rs
├── ageing_basis.rs
├── ageing_date.rs
├── ageing_policy.rs
├── ageing_bucket.rs
├── ageing_bucket_registry.rs
│
├── methods/
│   ├── mod.rs
│   ├── due_date_ageing.rs
│   ├── invoice_date_ageing.rs
│   ├── recognition_date_ageing.rs
│   ├── instalment_ageing.rs
│   └── custom_ageing_basis.rs
│
├── processing/
│   ├── mod.rs
│   ├── days_outstanding.rs
│   ├── days_overdue.rs
│   ├── bucket_resolution.rs
│   ├── item_ageing.rs
│   ├── debtor_ageing.rs
│   ├── portfolio_ageing.rs
│   └── historical_ageing.rs
│
└── verification/
    ├── mod.rs
    ├── date_validation.rs
    ├── bucket_validation.rs
    ├── ageing_completeness.rs
    └── ageing_reconciliation.rs
```

### 31\. Ageing invariants

Ageing shall be derived from original or validly amended dates and the requested assessment date.

It must not repeatedly increment a mutable `days_outstanding` field.

The same data snapshot, assessment date and policy must produce the same result regardless of how many times the calculation is requested.

### Illustrative receivables ageing

Total outstanding: $100,000

Current

### $45,000

Overdue

### $55,000

Bucket boundaries are illustrative, not permanently hardcoded policy.

### PART XVIII — IMPAIRMENT AND EXPECTED CREDIT LOSSES

### 32\. Consolidation of existing provision services

The existing `provision.rs`, `doubtful.rs` and `rates.rs` shall be reconciled into a unified impairment lifecycle.

```text
src/impairment/
├── mod.rs
├── impairment_context.rs
├── impairment_assessment.rs
├── assessment_identity.rs
├── assessment_date.rs
├── assessment_version.rs
├── impairment_policy_binding.rs
│
├── exposure/
│   ├── mod.rs
│   ├── eligible_receivable.rs
│   ├── gross_carrying_amount_binding.rs
│   ├── exposure_snapshot.rs
│   ├── contractual_cash_flow_binding.rs
│   ├── expected_cash_flow_binding.rs
│   └── collateral_evidence_binding.rs
│
├── assessment/
│   ├── mod.rs
│   ├── individual_assessment.rs
│   ├── collective_assessment.rs
│   ├── portfolio_segmentation.rs
│   ├── risk_grade_binding.rs
│   ├── default_evidence.rs
│   ├── credit_impaired_evidence.rs
│   └── assessment_result.rs
│
├── methodologies/
│   ├── mod.rs
│   ├── provision_matrix_binding.rs
│   ├── simplified_ecl_binding.rs
│   ├── general_ecl_binding.rs
│   ├── discounted_cash_shortfall_binding.rs
│   ├── historical_loss_binding.rs
│   └── applicable_standard_binding.rs
│
├── expected_credit_loss/
│   ├── mod.rs
│   ├── probability_of_default_binding.rs
│   ├── loss_given_default_binding.rs
│   ├── exposure_at_default_binding.rs
│   ├── twelve_month_ecl_binding.rs
│   ├── lifetime_ecl_binding.rs
│   ├── significant_credit_risk_change.rs
│   ├── forward_looking_scenarios.rs
│   ├── scenario_weight_binding.rs
│   └── model_result_binding.rs
│
├── provision_matrix/
│   ├── mod.rs
│   ├── matrix_definition.rs
│   ├── matrix_version.rs
│   ├── portfolio_segment.rs
│   ├── ageing_bucket_binding.rs
│   ├── historical_loss_rate_binding.rs
│   ├── adjusted_loss_rate_binding.rs
│   └── matrix_validation.rs
│
├── review/
│   ├── mod.rs
│   ├── assessment_preview.rs
│   ├── assumption_review.rs
│   ├── management_overlay.rs
│   ├── override_authority.rs
│   ├── approval_binding.rs
│   └── approved_snapshot.rs
│
└── recognition/
    ├── mod.rs
    ├── loss_allowance_request.rs
    ├── impairment_expense_binding.rs
    ├── impairment_reversal_binding.rs
    ├── accounting_receipt.rs
    └── impairment_reconciliation.rs
```

### 33\. Expected credit loss boundaries

Receivables owns the exposure population, assessment lifecycle, debtor evidence, segmentation and reconciliation.

Risk and authoritative calculation components own reusable credit-risk models and mathematical estimation.

Accounting owns the applicable impairment requirements and recognised loss allowance.

A fixed ageing percentage table alone does not establish IFRS 9 compliance.

The design must accommodate historical loss experience, current conditions, reasonable and supportable forward-looking information, individual assessments and probability-weighted outcomes where applicable.

### 34\. Illustrative provision matrix

### Illustrative loss allowance

| Ageing      | Exposure | Rate % | Loss   |
| ----------- | -------- | ------ | ------ |
| Current     | $45,000  |        | $225   |
| 1–30 days   | $25,000  |        | $500   |
| 31–60 days  | $15,000  |        | $750   |
| 61–90 days  | $8,000   |        | $1,200 |
| 91–180 days | $5,000   |        | $2,000 |
| 180+ days   | $2,000   |        | $1,500 |

Required allowance

### $6,175.00

Net carrying amount

### $93,825.00

Hypothetical rates for demonstration only. Production assessments require approved models, evidence and exact arithmetic.

### PART XIX — LOSS ALLOWANCE MANAGEMENT

### 35\. Recognised allowance lifecycle

```text
src/loss_allowances/
├── mod.rs
├── allowance_reference.rs
├── allowance_context.rs
├── opening_allowance_binding.rs
├── required_allowance.rs
├── recognised_allowance_binding.rs
├── allowance_adjustment.rs
├── allowance_increase.rs
├── allowance_release.rs
├── allowance_utilisation.rs
├── allowance_reinstatement.rs
├── foreign_exchange_binding.rs
├── allowance_rollforward.rs
├── assessment_coverage_guard.rs
└── allowance_reconciliation.rs
```

The same receivable must not be impaired twice through overlapping individual and collective assessment populations.

An allowance assessment is not a committed accounting entry until the authoritative accounting receipt has been obtained.

### 36\. Correct provision adjustment

Suppose the existing recognised loss allowance is $4,000 and a new approved assessment requires $6,000.

| Account                    | Debit  | Credit |
| -------------------------- | ------ | ------ |
| Impairment expense         | $2,000 |        |
| Receivables loss allowance |        | $2,000 |

If a subsequent assessment reduces the required allowance to $5,000:

| Account                    | Debit  | Credit |
| -------------------------- | ------ | ------ |
| Receivables loss allowance | $1,000 |        |
| Impairment reversal        |        | $1,000 |

Both entries balance.

The second example directly addresses the negative-adjustment journal defect found in the existing `provision.rs`.

Actual account selection and recognition shall remain with Accounting and Ledger Services.

### PART XX — CREDIT MONITORING

### 37\. Debtor financial behaviour

```text
src/credit_monitoring/
├── mod.rs
├── monitoring_context.rs
├── monitoring_policy.rs
├── debtor_exposure_snapshot.rs
├── payment_behaviour.rs
├── overdue_trend.rs
├── missed_payment.rs
├── repeated_payment_delay.rs
├── broken_payment_promise.rs
├── credit_limit_breach.rs
├── concentration_exposure.rs
├── deteriorating_credit_signal.rs
├── insolvency_evidence_binding.rs
├── credit_grade_change_binding.rs
├── risk_escalation_binding.rs
└── monitoring_evidence.rs
```

The existing fixed risk grades shall become versioned classifications.

Unknown classifications must produce explicit validation or policy-resolution errors rather than silently receiving a medium-risk rate.

### PART XXI — COLLECTIONS

### 38\. Receivable collection administration

```text
src/collections/
├── mod.rs
├── collection_case.rs
├── collection_registry.rs
├── collection_context.rs
├── collection_policy.rs
├── collection_priority.rs
│
├── queues/
│   ├── mod.rs
│   ├── overdue_queue.rs
│   ├── high_exposure_queue.rs
│   ├── broken_promise_queue.rs
│   ├── disputed_debt_queue.rs
│   └── collection_assignment.rs
│
├── communications/
│   ├── mod.rs
│   ├── reminder_request.rs
│   ├── statement_request.rs
│   ├── payment_notice.rs
│   ├── communication_preference.rs
│   ├── communication_authority.rs
│   ├── delivery_binding.rs
│   └── communication_history.rs
│
├── promises/
│   ├── mod.rs
│   ├── promise_to_pay.rs
│   ├── promised_amount.rs
│   ├── promised_date.rs
│   ├── promise_revision.rs
│   ├── fulfilled_promise.rs
│   └── broken_promise.rs
│
├── escalation/
│   ├── mod.rs
│   ├── escalation_policy.rs
│   ├── internal_escalation.rs
│   ├── external_collection_binding.rs
│   ├── legal_review_binding.rs
│   └── escalation_history.rs
│
└── lifecycle/
    ├── mod.rs
    ├── case_opening.rs
    ├── case_assignment.rs
    ├── case_suspension.rs
    ├── case_reactivation.rs
    ├── case_resolution.rs
    └── case_closure.rs
```

Collection activity must respect applicable debt-collection law, communication restrictions, debtor privacy and authorised hardship arrangements.

The system shall not autonomously threaten debtors or initiate legal proceedings.

### PART XXII — PAYMENT ARRANGEMENTS

### 39\. Negotiated settlement plans

```text
src/payment_arrangements/
├── mod.rs
├── arrangement_registry.rs
├── arrangement_request.rs
├── arrangement_agreement.rs
├── arrangement_authority.rs
│
├── schedules/
│   ├── mod.rs
│   ├── instalment_plan.rs
│   ├── deferred_payment_plan.rs
│   ├── graduated_payment_plan.rs
│   ├── lump_sum_settlement.rs
│   └── custom_payment_plan.rs
│
├── hardship/
│   ├── mod.rs
│   ├── hardship_request.rs
│   ├── affordability_binding.rs
│   ├── temporary_relief.rs
│   ├── payment_moratorium.rs
│   └── hardship_review.rs
│
└── lifecycle/
    ├── mod.rs
    ├── arrangement_approval.rs
    ├── arrangement_activation.rs
    ├── arrangement_revision.rs
    ├── arrangement_default.rs
    ├── arrangement_completion.rs
    └── arrangement_reconciliation.rs
```

A payment arrangement shall not erase the original debt or its historical terms.

### PART XXIII — RESTRUCTURING

### 40\. Receivable modifications

```text
src/restructuring/
├── mod.rs
├── restructuring_request.rs
├── original_obligation_binding.rs
├── restructuring_context.rs
├── restructuring_agreement.rs
├── maturity_extension.rs
├── instalment_restructuring.rs
├── interest_modification.rs
├── principal_concession.rs
├── settlement_concession.rs
├── debt_exchange_binding.rs
├── modification_measurement_binding.rs
├── derecognition_assessment_binding.rs
├── restructuring_approval.rs
├── replacement_obligation.rs
└── restructuring_reconciliation.rs
```

Accounting shall determine whether a modification results in continued recognition, adjustment or derecognition of the original financial asset.

### PART XXIV — DISPUTED RECEIVABLES

### 41\. Dispute management

```text
src/disputes/
├── mod.rs
├── dispute_registry.rs
├── dispute_reference.rs
├── dispute_context.rs
├── dispute_amount.rs
├── dispute_reason.rs
│
├── classifications/
│   ├── mod.rs
│   ├── invoice_dispute.rs
│   ├── pricing_dispute.rs
│   ├── quantity_dispute.rs
│   ├── service_dispute.rs
│   ├── payment_dispute.rs
│   ├── identity_dispute.rs
│   └── contractual_dispute.rs
│
├── evidence/
│   ├── mod.rs
│   ├── contract_evidence.rs
│   ├── delivery_evidence.rs
│   ├── payment_evidence.rs
│   ├── correspondence_binding.rs
│   └── evidence_validation.rs
│
└── resolution/
    ├── mod.rs
    ├── dispute_review.rs
    ├── collection_hold.rs
    ├── partial_resolution.rs
    ├── credit_adjustment_binding.rs
    ├── settlement_agreement.rs
    ├── dispute_rejection.rs
    ├── appeal_binding.rs
    └── resolution_history.rs
```

A disputed receivable remains distinguishable from a settled, written-off or impaired receivable.

### PART XXV — INTEREST AND PENALTIES

### 42\. Additional receivable charges

```text
src/charges/
├── mod.rs
├── charge_definition.rs
├── charge_authority.rs
├── charge_policy.rs
├── charge_eligibility.rs
│
├── interest/
│   ├── mod.rs
│   ├── contractual_interest.rs
│   ├── overdue_interest.rs
│   ├── interest_rate_binding.rs
│   ├── interest_basis.rs
│   ├── interest_accrual_binding.rs
│   ├── compounding_policy_binding.rs
│   └── interest_reconciliation.rs
│
├── penalties/
│   ├── mod.rs
│   ├── late_payment_charge.rs
│   ├── statutory_penalty_binding.rs
│   ├── penalty_limit_binding.rs
│   ├── penalty_calculation_binding.rs
│   └── penalty_reconciliation.rs
│
└── adjustments/
    ├── mod.rs
    ├── charge_waiver.rs
    ├── charge_reversal.rs
    ├── charge_correction.rs
    └── adjustment_authority.rs
```

Interest and penalties must have valid contractual or legal authority.

No universal interest rate, penalty rate or compounding convention shall be hardcoded.

### PART XXVI — BILLS AND NOTES RECEIVABLE

### 43\. Receivable instruments

```text
src/instruments/
├── mod.rs
├── instrument_reference.rs
├── instrument_classification.rs
├── instrument_registry.rs
│
├── bills/
│   ├── mod.rs
│   ├── bill_receivable.rs
│   ├── bill_acceptance.rs
│   ├── bill_maturity.rs
│   ├── bill_endorsement.rs
│   ├── bill_discounting_binding.rs
│   ├── bill_dishonour.rs
│   ├── bill_renewal.rs
│   └── bill_settlement.rs
│
├── notes/
│   ├── mod.rs
│   ├── promissory_note.rs
│   ├── note_terms.rs
│   ├── note_maturity.rs
│   ├── note_interest_binding.rs
│   ├── note_default.rs
│   └── note_settlement.rs
│
└── lifecycle/
    ├── mod.rs
    ├── instrument_registration.rs
    ├── instrument_recognition.rs
    ├── instrument_transfer.rs
    ├── instrument_derecognition.rs
    └── instrument_reconciliation.rs
```

Financial instrument valuation and discounting mathematics shall remain with authoritative calculation components.

### PART XXVII — GUARANTEES AND COLLATERAL

### 44\. Credit enhancement relationships

```text
src/credit_enhancements/
├── mod.rs
├── enhancement_reference.rs
├── enhancement_context.rs
│
├── guarantees/
│   ├── mod.rs
│   ├── guarantor_reference.rs
│   ├── guarantee_agreement_binding.rs
│   ├── guarantee_limit.rs
│   ├── guarantee_expiry.rs
│   └── guarantee_claim_binding.rs
│
├── collateral/
│   ├── mod.rs
│   ├── collateral_reference.rs
│   ├── collateral_valuation_binding.rs
│   ├── collateral_priority_binding.rs
│   ├── collateral_coverage.rs
│   └── collateral_realisation_binding.rs
│
└── insurance/
    ├── mod.rs
    ├── credit_insurance_binding.rs
    ├── insured_exposure.rs
    ├── coverage_limit_binding.rs
    ├── claim_reference.rs
    └── claim_settlement_binding.rs
```

Collateral and guarantees do not automatically extinguish the debtor's obligation.

Insurance owns insurance contracts and claims. Receivables manages their relationship to the underlying debt.

### PART XXVIII — FACTORING AND ASSIGNMENT

### 45\. Transfer of receivable rights

```text
src/assignments/
├── mod.rs
├── assignment_reference.rs
├── assignment_agreement.rs
├── assigned_receivable.rs
├── assignee_reference.rs
├── assignment_authority.rs
│
├── factoring/
│   ├── mod.rs
│   ├── factoring_agreement_binding.rs
│   ├── recourse_factoring.rs
│   ├── non_recourse_factoring.rs
│   ├── advance_binding.rs
│   ├── factoring_fee_binding.rs
│   └── factoring_settlement.rs
│
├── transfers/
│   ├── mod.rs
│   ├── full_assignment.rs
│   ├── partial_assignment.rs
│   ├── servicing_retention.rs
│   ├── debtor_notification_binding.rs
│   └── assignment_reversal.rs
│
└── accounting/
    ├── mod.rs
    ├── risk_transfer_evidence.rs
    ├── continuing_involvement_binding.rs
    ├── derecognition_binding.rs
    └── assignment_reconciliation.rs
```

Assignment of collection rights must not automatically result in financial derecognition.

Accounting determines the appropriate treatment.

### PART XXIX — OFFSETTING AND NETTING

### 46\. Receivable-payable relationships

```text
src/netting/
├── mod.rs
├── netting_context.rs
├── counterparty_binding.rs
├── receivable_reference.rs
├── payable_reference_binding.rs
├── legal_offset_right_binding.rs
├── settlement_intention_evidence.rs
├── netting_agreement.rs
├── netting_request.rs
├── partial_netting.rs
├── bilateral_netting.rs
├── multilateral_netting_binding.rs
├── netting_approval.rs
├── accounting_binding.rs
└── netting_reconciliation.rs
```

Receivables and Payables must remain separately traceable.

Financial statement offsetting shall occur only when applicable accounting requirements are satisfied.

### PART XXX — BAD DEBTS

### 47\. Expansion of `bad_debts.rs`

```text
src/bad_debts/
├── mod.rs
├── bad_debt_registry.rs
├── bad_debt_reference.rs
├── original_receivable_binding.rs
├── bad_debt_context.rs
│
├── assessment/
│   ├── mod.rs
│   ├── collectability_assessment.rs
│   ├── recovery_expectation.rs
│   ├── insolvency_evidence.rs
│   ├── legal_recovery_binding.rs
│   ├── write_off_eligibility.rs
│   └── assessment_evidence.rs
│
├── write_off/
│   ├── mod.rs
│   ├── write_off_request.rs
│   ├── full_write_off.rs
│   ├── partial_write_off.rs
│   ├── write_off_amount.rs
│   ├── write_off_approval.rs
│   ├── allowance_utilisation_binding.rs
│   ├── accounting_receipt.rs
│   └── write_off_reconciliation.rs
│
└── lifecycle/
    ├── mod.rs
    ├── written_off_status.rs
    ├── legal_claim_status.rs
    ├── collection_continuation.rs
    ├── debt_forgiveness.rs
    ├── legal_extinguishment.rs
    └── historical_record.rs
```

An accounting write-off does not necessarily extinguish the legal debt.

The legal claim, accounting carrying amount and operational recovery status must remain separate.

### PART XXXI — BAD DEBT RECOVERY

### 48\. Recovery subsystem

```text
src/recoveries/
├── mod.rs
├── recovery_registry.rs
├── recovery_identity.rs
├── written_off_debt_binding.rs
├── recovery_context.rs
├── recoverable_amount.rs
│
├── processing/
│   ├── mod.rs
│   ├── recovery_request.rs
│   ├── partial_recovery.rs
│   ├── full_recovery.rs
│   ├── excess_receipt.rs
│   ├── recovery_allocation.rs
│   ├── recovery_confirmation.rs
│   └── recovery_reversal.rs
│
├── accounting/
│   ├── mod.rs
│   ├── recovery_income_binding.rs
│   ├── reinstatement_binding.rs
│   ├── accounting_receipt.rs
│   └── recovery_reconciliation.rs
│
└── reporting/
    ├── mod.rs
    ├── recovered_amount.rs
    ├── remaining_recovery.rs
    ├── recovery_rate_binding.rs
    ├── recovery_history.rs
    └── recovery_summary.rs
```

### 49\. Recovery invariants

A recovery must reference an existing write-off or another valid recovery basis.

Negative recoveries shall not be accepted as ordinary receipts. Reversals require a separate authorised operation.

Amounts exceeding the outstanding recovery claim shall be classified explicitly rather than silently disappearing into the recovery balance.

Recovery recording, accounting recognition and debt status updates must be atomic where supported, or recoverably coordinated where they cross transaction boundaries.

### PART XXXII — LEGAL CLAIMS AND INSOLVENCY

### 50\. Legal recovery relationships

```text
src/legal/
├── mod.rs
├── legal_claim_reference.rs
├── legal_authority_binding.rs
├── enforceability_evidence.rs
├── limitation_period_binding.rs
├── legal_hold_binding.rs
│
├── proceedings/
│   ├── mod.rs
│   ├── legal_case_binding.rs
│   ├── judgment_receivable.rs
│   ├── settlement_order_binding.rs
│   ├── enforcement_status_binding.rs
│   └── legal_cost_binding.rs
│
└── insolvency/
    ├── mod.rs
    ├── insolvency_case_binding.rs
    ├── creditor_claim_reference.rs
    ├── claim_submission_binding.rs
    ├── claim_priority_binding.rs
    ├── distribution_receivable.rs
    ├── insolvency_recovery.rs
    └── claim_resolution.rs
```

The crate records relevant legal evidence and financial consequences. It shall not independently provide legal determinations or conduct legal proceedings.

### PART XXXIII — MULTI-CURRENCY RECEIVABLES

### 51\. Currency management

```text
src/currency/
├── mod.rs
├── contractual_currency.rs
├── receivable_currency.rs
├── settlement_currency.rs
├── functional_currency_binding.rs
├── presentation_currency_binding.rs
├── exchange_rate_binding.rs
├── exchange_rate_evidence.rs
├── cross_currency_settlement.rs
├── historical_rate_binding.rs
├── remeasurement_binding.rs
├── realised_exchange_difference.rs
├── unrealised_exchange_difference.rs
└── currency_reconciliation.rs
```

Original currency amounts must remain preserved.

Amounts denominated in different currencies shall not be summed as if they represent the same monetary unit.

Accounting owns foreign-currency recognition and remeasurement.

### PART XXXIV — INTERCOMPANY RECEIVABLES

### 52\. Related organisation obligations

```text
src/intercompany/
├── mod.rs
├── related_entity_binding.rs
├── intercompany_agreement.rs
├── intercompany_receivable.rs
├── reciprocal_payable_binding.rs
├── reciprocal_confirmation.rs
├── transfer_reference.rs
├── intercompany_settlement.rs
├── intercompany_discrepancy.rs
├── elimination_binding.rs
├── consolidation_binding.rs
└── intercompany_reconciliation.rs
```

Group Accounting owns consolidation and elimination.

Receivables provides independently traceable entity-level obligations and reciprocal confirmation evidence.

### PART XXXV — PUBLIC-SECTOR RECEIVABLES

### 53\. Government and institutional requirements

```text
src/public_sector/
├── mod.rs
├── public_sector_context.rs
├── statutory_obligation_binding.rs
├── public_service_receivable.rs
├── licence_fee_receivable.rs
├── permit_fee_receivable.rs
├── fine_receivable_binding.rs
├── tax_receivable_binding.rs
├── grant_receivable_binding.rs
├── intergovernmental_receivable.rs
├── public_revenue_binding.rs
├── statutory_relief_binding.rs
├── public_debt_recovery.rs
└── public_sector_reconciliation.rs
```

Taxation and applicable public-sector components remain authoritative for statutory assessments.

Receivables manages the recognised amounts owed, their collection status and settlement allocation.

### PART XXXVI — ACCOUNTING INTEGRATION

### 54\. Receivable accounting facts

```text
src/accounting/
├── mod.rs
├── accounting_context.rs
├── accounting_policy_binding.rs
├── account_purpose_binding.rs
├── accounting_dimension_binding.rs
│
├── facts/
│   ├── mod.rs
│   ├── receivable_recognition_fact.rs
│   ├── receivable_adjustment_fact.rs
│   ├── settlement_fact.rs
│   ├── discount_fact.rs
│   ├── customer_credit_fact.rs
│   ├── interest_fact.rs
│   ├── impairment_fact.rs
│   ├── write_off_fact.rs
│   ├── recovery_fact.rs
│   ├── restructuring_fact.rs
│   └── assignment_fact.rs
│
├── recognition/
│   ├── mod.rs
│   ├── recognition_request.rs
│   ├── journal_draft_binding.rs
│   ├── posting_request_binding.rs
│   ├── committed_receipt.rs
│   ├── rejected_receipt.rs
│   ├── uncertain_outcome.rs
│   └── reversal_binding.rs
│
└── verification/
    ├── mod.rs
    ├── ledger_reference_validation.rs
    ├── recognised_amount_validation.rs
    ├── accounting_completeness.rs
    └── accounting_reconciliation.rs
```

### 55\. Illustrative accounting lifecycle

Assume a recognised credit sale of $1,000, ignoring tax for simplicity.

| Event                            | Debit                   | Credit              |
| -------------------------------- | ----------------------- | ------------------- |
| Credit sale                      | Receivables $1,000      | Revenue $1,000      |
| Customer pays $600               | Bank $600               | Receivables $600    |
| Loss allowance of $100           | Impairment expense $100 | Loss allowance $100 |
| Write off $100 against allowance | Loss allowance $100     | Receivables $100    |

The resulting balances are:

Remaining gross receivables

### $300.00

Original receivable $1,000

Confirmed settlement

−$600

Write-off

−$100

Remaining gross receivable $300

Remaining loss allowance $0

Net carrying amount $300

These are illustrative accounting effects. The Receivables crate shall submit domain facts and obtain authoritative accounting receipts, rather than independently posting financial entries.

### PART XXXVII — CONTROL ACCOUNT RECONCILIATION

### 56\. Receivable-specific reconciliation

```text
src/reconciliation/
├── mod.rs
├── reconciliation_context.rs
├── reconciliation_snapshot.rs
├── reconciliation_request.rs
│
├── control_account/
│   ├── mod.rs
│   ├── receivable_total.rs
│   ├── ledger_control_balance_binding.rs
│   ├── control_account_reference.rs
│   ├── snapshot_alignment.rs
│   ├── reconciliation_request_binding.rs
│   └── reconciliation_report_binding.rs
│
├── open_items/
│   ├── mod.rs
│   ├── invoice_reconciliation.rs
│   ├── allocation_reconciliation.rs
│   ├── receipt_reconciliation.rs
│   ├── customer_credit_reconciliation.rs
│   └── outstanding_item_reconciliation.rs
│
├── impairment/
│   ├── mod.rs
│   ├── allowance_reconciliation.rs
│   ├── write_off_reconciliation.rs
│   ├── recovery_reconciliation.rs
│   └── carrying_amount_reconciliation.rs
│
└── discrepancies/
    ├── mod.rs
    ├── missing_posting.rs
    ├── duplicate_posting.rs
    ├── missing_open_item.rs
    ├── allocation_difference.rs
    ├── currency_difference.rs
    ├── timing_difference.rs
    ├── rounding_difference.rs
    ├── discrepancy_evidence.rs
    └── ledger_services_binding.rs
```

### 57\. Independent reconciliation

Receivables open items

### $100,000

Operational projection

General ledger control

### $100,250

Authoritative ledger snapshot

Unresolved difference

### $250

Investigation required

Ledger Services reconciliation lifecycle

Both balances must refer to the same Book, currency, control account and committed snapshot.

A difference shall not be concealed by modifying debtor balances to force agreement.

### PART XXXVIII — CONTINUOUS RECEIVABLES

### 58\. Real-time financial visibility

```text
src/continuous/
├── mod.rs
├── continuous_context.rs
├── current_receivables.rs
├── current_overdue_amount.rs
├── current_credit_exposure.rs
├── current_unallocated_receipts.rs
├── current_loss_allowance_binding.rs
├── current_net_carrying_amount.rs
├── incremental_projection.rs
├── committed_snapshot_binding.rs
├── effective_date_projection.rs
├── projection_freshness.rs
└── continuous_reconciliation.rs
```

As with Vimbai Accounting, users shall not need to wait for month-end or year-end to see receivable information.

Once an authorised transaction has been committed, its effects shall become available through consistent projections.

Users must be able to query receivables at any supported historical or current point in time.

Pending operations, stale projections and recognised balances shall be clearly distinguishable.

### PART XXXIX — FORECASTING AND CASH COLLECTION

### 59\. Receivable forecasting contracts

```text
src/forecasting/
├── mod.rs
├── forecast_context.rs
├── contractual_collection_schedule.rs
├── expected_collection_schedule.rs
├── overdue_collection_projection.rs
├── payment_behaviour_binding.rs
├── collection_probability_binding.rs
├── expected_cash_flow_binding.rs
├── scenario_binding.rs
├── treasury_forecast_binding.rs
├── budget_forecast_binding.rs
└── forecast_provenance.rs
```

Receivables supplies expected inflow information to Treasury, Finance and Budgeting.

Forecasts must never be presented as actual receipts.

### Illustrative collection forecast

Expected collections are estimates, not recognised cash balances.

### PART XL — STATEMENTS AND DOCUMENTS

### 60\. Debtor document contracts

```text
src/documents/
├── mod.rs
├── debtor_statement_binding.rs
├── open_item_statement_binding.rs
├── balance_confirmation_binding.rs
├── invoice_reference_binding.rs
├── receipt_document_binding.rs
├── credit_note_binding.rs
├── debit_note_binding.rs
├── payment_plan_binding.rs
├── collection_notice_binding.rs
├── ageing_report_binding.rs
├── write_off_report_binding.rs
├── recovery_report_binding.rs
├── impairment_report_binding.rs
└── document_verification_binding.rs
```

### 61\. Illustrative debtor statement

### VIMBAI

Example Business Ltd.

ACCOUNT STATEMENT

November 2026

Debtor

Example Customer

Account reference

AR-001

| Date   | Description      | Amount |
| ------ | ---------------- | ------ |
| Nov 1  | Opening balance  | $500   |
| Nov 5  | Invoice 001      | $800   |
| Nov 12 | Payment received | −$600  |
| Nov 18 | Invoice 002      | $400   |
| Nov 25 | Credit note      | −$100  |

Outstanding balance

### $1,000

Illustrative statement. The Documents component owns rendering.

### PART XLI — REPORTING

### 62\. Receivables reports

```text
src/reporting/
├── mod.rs
├── reporting_context.rs
├── reporting_snapshot.rs
│
├── balances/
│   ├── mod.rs
│   ├── debtor_balance_report.rs
│   ├── receivables_summary.rs
│   ├── open_item_report.rs
│   ├── currency_balance_report.rs
│   └── historical_balance_report.rs
│
├── ageing/
│   ├── mod.rs
│   ├── ageing_summary.rs
│   ├── detailed_ageing_report.rs
│   ├── overdue_report.rs
│   └── maturity_analysis.rs
│
├── collections/
│   ├── mod.rs
│   ├── collection_performance.rs
│   ├── payment_promise_report.rs
│   ├── payment_arrangement_report.rs
│   ├── disputed_receivables_report.rs
│   └── collection_case_report.rs
│
├── impairment/
│   ├── mod.rs
│   ├── loss_allowance_report.rs
│   ├── allowance_rollforward_report.rs
│   ├── credit_risk_exposure_report.rs
│   ├── write_off_report.rs
│   └── recovery_report.rs
│
└── controls/
    ├── mod.rs
    ├── credit_limit_report.rs
    ├── unallocated_receipt_report.rs
    ├── customer_credit_report.rs
    ├── reconciliation_report_binding.rs
    └── report_provenance.rs
```

### PART XLII — RECEIVABLES ANALYTICS

### 63\. Domain-specific analytical facts

```text
src/analytics/
├── mod.rs
├── receivable_turnover_binding.rs
├── days_sales_outstanding_binding.rs
├── average_collection_period_binding.rs
├── collection_effectiveness_binding.rs
├── overdue_ratio_binding.rs
├── bad_debt_ratio_binding.rs
├── recovery_rate_binding.rs
├── credit_utilisation_binding.rs
├── debtor_concentration_binding.rs
├── payment_behaviour_analysis.rs
├── historical_comparison.rs
├── portfolio_segmentation.rs
└── analytics_evidence.rs
```

Reusable analytical formulas shall remain in authoritative calculation components.

The Receivables crate supplies the correctly scoped financial data, definitions and result provenance.

### 64\. Illustrative management dashboard

### Receivables overview

Illustrative data

Gross receivables

### $250,000

Overdue receivables

### $85,000

Loss allowance

### $12,500

Net carrying amount

### $237,500

Active debtors

### 1,420

Days sales outstanding

### 38 days

### Outstanding balance trend

### Receivable composition

### PART XLIII — VIMBAI INTELLIGENCE INTEGRATION

### 65\. Explainable receivable signals

```text
src/signals/
├── mod.rs
├── approaching_due_date.rs
├── overdue_receivable.rs
├── deteriorating_payment_behaviour.rs
├── increasing_credit_exposure.rs
├── excessive_credit_concentration.rs
├── broken_payment_promise.rs
├── unusual_credit_note.rs
├── repeated_receipt_reversal.rs
├── unallocated_receipt_signal.rs
├── possible_duplicate_invoice.rs
├── potential_impairment_signal.rs
├── reconciliation_difference.rs
├── recovery_opportunity.rs
└── intelligence_binding.rs
```

Receivables shall provide deterministic, explainable domain signals without requiring artificial intelligence.

Vimbai Intelligence may consume those signals for cross-domain reasoning and recommendations.

### PART XLIV — MULTIMODAL AND OCR+

### 66\. Receivable evidence extraction

```text
src/extraction/
├── mod.rs
├── invoice_extraction_binding.rs
├── receipt_extraction_binding.rs
├── debtor_statement_binding.rs
├── physical_ledger_binding.rs
├── credit_agreement_binding.rs
├── payment_confirmation_binding.rs
├── bank_statement_binding.rs
├── promissory_note_binding.rs
├── legal_document_binding.rs
├── extracted_field_mapping.rs
├── extraction_confidence_binding.rs
├── duplicate_document_detection_binding.rs
├── human_review_binding.rs
└── extraction_provenance.rs
```

Users shall be able to migrate existing debtor records from physical books, spreadsheets, invoices, receipts and other accounting systems.

OCR output is evidence requiring validation. It must not automatically establish that a debt or payment is genuine.

### PART XLV — APPROVALS

### 67\. Receivable-specific authorisation

```text
src/approvals/
├── mod.rs
├── approval_context.rs
├── approval_requirement_binding.rs
├── credit_limit_approval.rs
├── credit_exception_approval.rs
├── receivable_adjustment_approval.rs
├── credit_note_approval.rs
├── refund_approval.rs
├── payment_arrangement_approval.rs
├── restructuring_approval.rs
├── impairment_approval.rs
├── write_off_approval.rs
├── recovery_adjustment_approval.rs
├── assignment_approval.rs
├── netting_approval.rs
├── approval_version_binding.rs
└── approval_evidence.rs
```

Approvals shall bind to exact operation identities, amounts, currencies, affected receivables and versions.

General approval workflow execution remains outside this crate.

### PART XLVI — SECURITY AND PRIVACY

### 68\. Zero-trust integration

```text
src/security/
├── mod.rs
├── authenticated_actor_binding.rs
├── organisation_scope_binding.rs
├── book_scope_binding.rs
├── debtor_scope_binding.rs
├── receivable_access_binding.rs
├── credit_authority_binding.rs
├── allocation_authority_binding.rs
├── adjustment_authority_binding.rs
├── impairment_authority_binding.rs
├── write_off_authority_binding.rs
├── recovery_authority_binding.rs
├── segregation_of_duties.rs
├── sensitive_data_guard.rs
├── export_authorisation.rs
└── security_evidence.rs
```

### 69\. Privacy contracts

```text
src/privacy/
├── mod.rs
├── debtor_data_classification.rs
├── financial_information_privacy.rs
├── contact_information_minimisation.rs
├── debtor_self_service_scope.rs
├── collection_agent_scope.rs
├── field_disclosure_binding.rs
├── redaction_binding.rs
├── retention_policy_binding.rs
├── legal_hold_binding.rs
└── privacy_evidence.rs
```

An employee authorised to collect a particular debt shall not automatically gain access to every debtor's financial information.

Client-supplied roles, permissions or ownership claims shall not constitute authoritative access evidence.

### PART XLVII — FRAUD EVIDENCE

### 70\. Receivable-specific fraud indicators

```text
src/fraud_evidence/
├── mod.rs
├── fictitious_receivable_signal.rs
├── duplicate_invoice_signal.rs
├── unauthorised_credit_note.rs
├── suspicious_write_off.rs
├── unexplained_balance_adjustment.rs
├── duplicate_receipt_signal.rs
├── misallocated_receipt_signal.rs
├── unusual_refund_signal.rs
├── altered_payment_evidence.rs
├── unexpected_debtor_detail_change.rs
├── concealed_overdue_balance.rs
├── inconsistent_impairment_assessment.rs
├── unusual_recovery_signal.rs
├── risk_escalation_binding.rs
└── incident_binding.rs
```

These signals require investigation and shall not be treated as automatic findings of fraud.

### PART XLVIII — OFFLINE-FIRST RECEIVABLES

### 71\. Offline operation

```text
src/offline/
├── mod.rs
├── offline_context.rs
├── local_debtor_registration.rs
├── local_receivable_registration.rs
├── local_receipt_recording.rs
├── local_allocation.rs
├── local_ageing.rs
├── local_statement_generation.rs
├── cached_credit_policy.rs
├── cached_authority_binding.rs
├── offline_credit_reservation.rs
├── provisional_receivable.rs
├── provisional_settlement.rs
├── deferred_verification.rs
├── deferred_accounting_binding.rs
├── synchronisation_binding.rs
└── offline_reconciliation.rs
```

| Operation                                  | Offline support                        |
| ------------------------------------------ | -------------------------------------- |
| Register a debtor                          | Yes                                    |
| Record a receivable                        | Yes, subject to local authority        |
| Record cash received                       | Yes                                    |
| Record external payment evidence           | Yes                                    |
| Allocate a confirmed local receipt         | Yes                                    |
| Calculate ageing                           | Yes                                    |
| Generate debtor statements                 | Yes                                    |
| Assess impairment                          | With valid local policies and evidence |
| Approve a write-off                        | Where valid local authority exists     |
| Confirm external bank settlement           | Requires sufficient evidence           |
| Verify current external credit information | Requires current evidence              |
| Transfer money                             | Outside Receivables responsibility     |

A user shall not require an internet connection merely to maintain a local debtor register.

### PART XLIX — DISTRIBUTED AND FEDERATED RECEIVABLES

### 72\. Distributed domain contracts

```text
src/distributed/
├── mod.rs
├── distributed_context.rs
├── receivable_authority_scope.rs
├── organisation_partition.rs
├── branch_authority_binding.rs
├── authority_epoch_binding.rs
├── distributed_debtor_reference.rs
├── distributed_receivable_identity.rs
├── distributed_receipt_identity.rs
├── distributed_credit_exposure.rs
├── delegated_credit_authority.rs
├── allocation_conflict.rs
├── settlement_conflict.rs
├── write_off_conflict.rs
├── partition_context.rs
├── cross_entity_reconciliation.rs
├── federation_binding.rs
└── authoritative_confirmation.rs
```

Multiple branches must not independently consume the same available credit limit or allocate the same receipt without coordination.

Where disconnected authorities cannot safely establish a final outcome, the operation must remain provisional or require a valid preallocated authority reservation.

Runtime and Synchronisation own distributed infrastructure.

### PART L — CONCURRENCY AND IDEMPOTENCY

### 73\. Domain concurrency guards

```text
src/concurrency/
├── mod.rs
├── operation_identity.rs
├── expected_version.rs
├── receivable_version_guard.rs
├── debtor_version_guard.rs
├── credit_limit_guard.rs
├── exposure_reservation_guard.rs
├── receipt_capacity_guard.rs
├── allocation_capacity_guard.rs
├── adjustment_identity_guard.rs
├── impairment_version_guard.rs
├── allowance_coverage_guard.rs
├── write_off_capacity_guard.rs
├── recovery_capacity_guard.rs
├── settlement_identity_guard.rs
├── conflict_classification.rs
└── reconciliation_binding.rs
```

### 74\. Concurrent allocation example

Unallocated customer receipt

### $1,000

Device A

### $700

Allocation request

Device B

### $600

Allocation request

Atomic receipt capacity validation

A committed first

$700 allocated

B conflicts

Only $300 remains

### 75\. Idempotency requirements

| Repeated operation                       | Required behaviour                 |
| ---------------------------------------- | ---------------------------------- |
| Receivable origination                   | No duplicate obligation            |
| Invoice import                           | No duplicate recognition           |
| Receipt registration                     | No duplicate receipt               |
| Receipt allocation                       | No duplicate allocation            |
| Credit note application                  | No duplicate adjustment            |
| Impairment calculation                   | Same result for identical snapshot |
| Impairment recognition                   | No duplicate allowance             |
| Write-off                                | No duplicate financial effect      |
| Recovery                                 | No duplicate recovery              |
| Settlement reversal                      | No duplicate reopening             |
| Same operation ID with different payload | Explicit conflict                  |

### PART LI — RESILIENCE AND RECOVERY

### 76\. Recovery contracts

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── interrupted_origination.rs
├── interrupted_receipt_registration.rs
├── interrupted_allocation.rs
├── interrupted_credit_reservation.rs
├── interrupted_adjustment.rs
├── interrupted_impairment_assessment.rs
├── interrupted_allowance_recognition.rs
├── interrupted_write_off.rs
├── interrupted_bad_debt_recovery.rs
├── interrupted_assignment.rs
├── uncertain_accounting_outcome.rs
├── uncertain_settlement_outcome.rs
├── projection_recovery_binding.rs
├── recovery_plan.rs
├── recovery_verification.rs
└── recovery_evidence.rs
```

| Failure                       | Required outcome                         |
| ----------------------------- | ---------------------------------------- |
| Power interruption            | Recover durable committed state          |
| Accounting timeout            | Preserve uncertain outcome               |
| Payment evidence unavailable  | Keep settlement unconfirmed              |
| Interrupted allocation        | No duplicated receipt consumption        |
| Partial impairment processing | No false completed assessment            |
| Interrupted write-off         | Reconcile authoritative financial effect |
| Network partition             | Protect committed obligations            |
| Duplicate retry               | Return or reconcile existing result      |
| Database failure              | No false success                         |
| Organisation failure          | Contain affected failure domain          |
| Corrupted projection          | Rebuild from authoritative evidence      |

### PART LII — COMPLIANCE AND ACCOUNTING STANDARDS

### 77\. Compliance integration

```text
src/compliance/
├── mod.rs
├── credit_regulation_binding.rs
├── debt_collection_requirement.rs
├── consumer_protection_binding.rs
├── interest_restriction_binding.rs
├── penalty_restriction_binding.rs
├── debtor_privacy_requirement.rs
├── statutory_receivable_binding.rs
├── limitation_period_binding.rs
├── legal_offset_requirement.rs
├── record_retention_binding.rs
└── compliance_evidence.rs
```

### 78\. Applicable accounting frameworks

| Standard           | Relevant area                                    |
| ------------------ | ------------------------------------------------ |
| IFRS 9             | Financial instruments and expected credit losses |
| IFRS 7             | Financial instrument and credit-risk disclosures |
| IFRS 15            | Revenue-related receivables and contract assets  |
| IAS 32             | Presentation and offsetting                      |
| IAS 21             | Foreign currency transactions                    |
| IAS 24             | Related-party receivables                        |
| IFRS 16            | Applicable lease receivables                     |
| IFRS for SMEs      | Applicable financial instrument requirements     |
| IPSAS 41           | Public-sector financial instruments              |
| IPSAS 47           | Public-sector revenue                            |
| National standards | Jurisdiction-specific requirements               |

The crate shall distinguish a receivable from a contract asset, contingent asset, unrecognised claim and other economic rights.

Accounting owns the applicable recognition and measurement policies.

No compliance or certification claim shall be made without independent verification.

### PART LIII — AUDIT EVIDENCE

### 79\. Independent verification contracts

```text
src/audit/
├── mod.rs
├── debtor_registration_evidence.rs
├── origination_evidence.rs
├── credit_decision_evidence.rs
├── receipt_evidence.rs
├── allocation_evidence.rs
├── adjustment_evidence.rs
├── collection_evidence.rs
├── impairment_evidence.rs
├── allowance_evidence.rs
├── write_off_evidence.rs
├── recovery_evidence.rs
├── reconciliation_evidence.rs
├── external_confirmation_binding.rs
├── historical_provenance.rs
└── audit_binding.rs
```

An independent auditor must be able to trace a receivable from its economic origin through every recognised movement and eventual settlement or derecognition.

Audit retains ownership of independent audit procedures and assurance conclusions.

### PART LIV — POLICY MANAGEMENT

### 80\. Receivables policies

```text
src/policies/
├── mod.rs
├── receivable_policy.rs
├── policy_registry.rs
├── policy_resolution.rs
├── policy_version.rs
├── policy_effective_date.rs
├── policy_validation.rs
│
├── credit/
│   ├── mod.rs
│   ├── credit_limit_policy.rs
│   ├── credit_terms_policy.rs
│   ├── credit_hold_policy.rs
│   └── credit_exception_policy.rs
│
├── settlement/
│   ├── mod.rs
│   ├── allocation_policy.rs
│   ├── overpayment_policy.rs
│   ├── discount_policy.rs
│   └── refund_policy.rs
│
├── impairment/
│   ├── mod.rs
│   ├── ageing_policy.rs
│   ├── assessment_policy.rs
│   ├── segmentation_policy.rs
│   ├── model_selection_binding.rs
│   └── write_off_policy.rs
│
└── collections/
    ├── mod.rs
    ├── reminder_policy.rs
    ├── escalation_policy.rs
    ├── hardship_policy.rs
    ├── restructuring_policy.rs
    └── recovery_policy.rs
```

All policy definitions must be versioned and effective-dated.

No arbitrary hardcoded debtor limits, ageing buckets, credit rates, recovery limits or portfolio sizes shall determine financial correctness.

### PART LV — DOMAIN EVENTS

### 81\. Receivable events

```text
src/events/
├── mod.rs
├── receivable_event.rs
├── debtor_registered.rs
├── credit_limit_established.rs
├── credit_limit_changed.rs
├── receivable_recognised.rs
├── receivable_adjusted.rs
├── receipt_registered.rs
├── receipt_confirmed.rs
├── receipt_allocated.rs
├── allocation_reversed.rs
├── receivable_settled.rs
├── receivable_reopened.rs
├── receivable_overdue.rs
├── dispute_registered.rs
├── payment_promise_recorded.rs
├── arrangement_approved.rs
├── receivable_restructured.rs
├── impairment_assessed.rs
├── allowance_recognised.rs
├── receivable_written_off.rs
├── bad_debt_recovered.rs
├── receivable_assigned.rs
├── discrepancy_detected.rs
├── reconciliation_completed.rs
└── publication_binding.rs
```

Event publication must be coordinated with durable state changes.

General event delivery, streaming and retry infrastructure remain outside Receivables.

### PART LVI — QUERIES

### 82\. Query subsystem

```text
src/queries/
├── mod.rs
├── debtor_lookup.rs
├── receivable_lookup.rs
├── open_item_lookup.rs
├── debtor_balance_query.rs
├── historical_balance_query.rs
├── transaction_history.rs
├── outstanding_receivables.rs
├── overdue_receivables.rs
├── ageing_query.rs
├── credit_exposure_query.rs
├── receipt_lookup.rs
├── allocation_lookup.rs
├── unallocated_receipt_query.rs
├── customer_credit_query.rs
├── impairment_query.rs
├── allowance_query.rs
├── write_off_query.rs
├── recovery_query.rs
├── collection_case_query.rs
├── disputed_receivable_query.rs
├── committed_snapshot.rs
├── pagination_binding.rs
├── streaming_query.rs
└── aggregate_query.rs
```

The existing 2,000-record limits must be removed from correctness-critical aggregate calculations.

Pagination may limit what is displayed, but it must never silently limit the financial population being measured.

### PART LVII — DEBTOR SELF-SERVICE

### 83\. Authorised debtor views

```text
src/self_service/
├── mod.rs
├── debtor_context.rs
├── outstanding_balance_view.rs
├── invoice_history_view.rs
├── receipt_history_view.rs
├── payment_schedule_view.rs
├── statement_request.rs
├── balance_confirmation_request.rs
├── payment_evidence_submission.rs
├── payment_arrangement_request.rs
├── dispute_submission.rs
└── authorised_profile_update.rs
```

### My account

Example debtor view

Outstanding balance

### $1,250.00

$350 overdue

Invoices

Outstanding obligations

Receipts

Payment history

Payment plan

Scheduled payments

Statements

Account history

Disputes

Query an obligation

Due dates

Upcoming obligations

The crate shall provide authorised data contracts. User interface implementation belongs to the presentation layers.

### PART LVIII — IMPORT AND EXPORT

### 84\. Import subsystem

```text
src/import/
├── mod.rs
├── import_request.rs
├── source_mapping.rs
├── debtor_mapping.rs
├── receivable_mapping.rs
├── opening_balance_mapping.rs
├── invoice_mapping.rs
├── receipt_mapping.rs
├── allocation_mapping.rs
├── ageing_mapping.rs
├── impairment_mapping.rs
├── write_off_mapping.rs
├── recovery_mapping.rs
├── duplicate_detection.rs
├── import_preview.rs
├── import_validation.rs
└── import_reconciliation.rs
```

### 85\. Export subsystem

```text
src/export/
├── mod.rs
├── export_request.rs
├── export_scope.rs
├── debtor_register_export.rs
├── receivable_register_export.rs
├── open_item_export.rs
├── ageing_report_export.rs
├── collection_report_export.rs
├── impairment_report_export.rs
├── recovery_report_export.rs
├── accounting_export_binding.rs
├── redaction_binding.rs
└── export_receipt.rs
```

Generic spreadsheet, CSV, PDF and Book serialization remain outside this crate.

### PART LIX — LEGACY MIGRATION

### 86\. Existing persistent records

The verified source references the following existing store record kinds:

| Existing record constant | Proposed destination                      |
| ------------------------ | ----------------------------------------- |
| DEBTOR_TRANSACTION       | Sales ledger movements and projections    |
| DEBTOR_RECORD            | Debtor register and receivable exposure   |
| DOUBTFUL_DEBTOR          | Impairment assessment evidence            |
| PROVISION_POLICY         | Versioned impairment policies             |
| PROVISION_JOURNAL        | Historical allowance recognition evidence |
| DOUBTFUL_PROVISION       | Historical impairment assessments         |
| BAD_DEBT_RECORD          | Write-off and recovery claims             |
| RECOVERY_JOURNAL         | Historical recovery evidence              |

The underlying database definitions and complete consumers require further inspection before physical migration.

### 87\. Migration subsystem

```text
src/migration/
├── mod.rs
├── legacy_debtor_transaction.rs
├── legacy_debtor_record.rs
├── legacy_doubtful_debtor.rs
├── legacy_provision_policy.rs
├── legacy_provision_journal.rs
├── legacy_doubtful_provision.rs
├── legacy_bad_debt_record.rs
├── legacy_recovery_journal.rs
├── legacy_ageing_value.rs
├── legacy_risk_grade.rs
├── legacy_rate.rs
├── legacy_account_code.rs
├── legacy_numeric_fallback.rs
├── legacy_refund_semantics.rs
├── duplicate_exposure_resolution.rs
├── historical_balance_reconstruction.rs
├── unbalanced_journal_detection.rs
├── ledger_receipt_reconciliation.rs
├── migration_validation.rs
└── migration_receipt.rs
```

### 88\. Compatibility subsystem

```text
src/compatibility/
├── mod.rs
├── legacy_sales_ledger_exports.rs
├── legacy_bad_debt_exports.rs
├── legacy_provision_exports.rs
├── legacy_doubtful_exports.rs
├── legacy_rates_exports.rs
├── legacy_commands.rs
├── legacy_responses.rs
├── legacy_service_routes.rs
├── contract_versions.rs
├── deprecation.rs
└── compatibility_validation.rs
```

### 89\. Existing public function migration

| Existing function                | Proposed destination                         |
| -------------------------------- | -------------------------------------------- |
| add_debtor_transaction()         | Origination and typed sales ledger movements |
| control_summary()                | Receivable control-account projections       |
| debtor_balance()                 | Authoritative balance queries                |
| list_debtors()                   | Debtor registry queries                      |
| reconcile()                      | Ledger Services reconciliation binding       |
| register_debt()                  | Bad debt registration                        |
| get_bad_debt()                   | Bad debt queries                             |
| list_bad_debts()                 | Bad debt queries                             |
| record_recovery()                | Recovery processing                          |
| recovery_summary()               | Recovery reporting                           |
| create_provision_policy()        | Impairment policy registry                   |
| list_provision_policies()        | Policy queries                               |
| provision::add_debtor()          | Canonical exposure registration              |
| provision::calculate_provision() | Impairment assessment preview                |
| create_journal()                 | Approved allowance recognition               |
| provision_history()              | Historical impairment queries                |
| doubtful::add_debtor()           | Canonical exposure registration              |
| assess_debtor()                  | Individual impairment assessment             |
| doubtful::calculate_provision()  | Unified impairment assessment                |
| create_provision()               | Approved impairment snapshot                 |
| list_provisions()                | Impairment history queries                   |
| doubtful::list_debtors()         | Impairment exposure queries                  |
| share_of()                       | Exact calculation contract                   |
| rung()                           | Versioned policy resolution                  |
| stored_rate()                    | Validated rate representation                |
| name_of()                        | Debtor reference projection                  |

### 90\. Migration safeguards

Historical records shall not be silently deleted, rewritten or treated as verified Ledger Core transactions merely because they contain journal-shaped JSON.

Migration must identify repeated ageing increments, inconsistent refunds, overlapping impairment populations, unbalanced journal drafts, invalid numeric fallbacks and recovery overpayments.

Corrections shall be authorised, independently traceable and applied through the appropriate accounting mechanisms.

### PART LX — MONETARY PRECISION

### 91\. Exact arithmetic requirements

| Value               | Representation                        |
| ------------------- | ------------------------------------- |
| Original receivable | Exact Money                           |
| Outstanding amount  | Exact Money                           |
| Receipt amount      | Exact Money                           |
| Allocated amount    | Exact Money                           |
| Loss allowance      | Exact Money                           |
| Write-off amount    | Exact Money                           |
| Recovery amount     | Exact Money                           |
| Credit limit        | Exact Money                           |
| Percentage          | Exact decimal or rational             |
| Exchange rate       | Authoritative exact rate              |
| Days overdue        | Validated date-derived quantity       |
| Risk probability    | Explicit precision and model contract |

Vimbai's existing six-decimal monetary wire-boundary policy shall be preserved.

Internal precision and currency settlement rounding must follow authoritative monetary policies.

The existing `rates.rs` implementation's unconditional two-decimal rounding shall not become a universal receivables rule.

### PART LXI — SCALABILITY

### 92\. Workload management

```text
src/workloads/
├── mod.rs
├── workload_descriptor.rs
├── debtor_import_workload.rs
├── receivable_import_workload.rs
├── receipt_import_workload.rs
├── allocation_workload.rs
├── ageing_workload.rs
├── impairment_workload.rs
├── collection_queue_workload.rs
├── statement_generation_binding.rs
├── reconciliation_workload.rs
├── projection_rebuild_workload.rs
├── partitioning_contract.rs
├── streaming_contract.rs
├── cancellation_contract.rs
└── resource_requirements.rs
```

### 93\. Intended scale

Individual

A single amount owed on an offline mobile device

Small business

Customer accounts and credit sales

Enterprise

Large debtor registers and concurrent allocations

Distributed organisation

Partitioned portfolios and independent processing authorities

Government

Large statutory receivable populations

Global infrastructure

Billions of historical financial movements across independent organisations

Required characteristics include indexed retrieval, incremental projections, bounded memory, partition-aware processing, streaming imports, snapshot-consistent aggregation, configurable resource budgets and backpressure.

These are scalability targets requiring benchmarks, not verified existing performance.

### PART LXII — MACHINE-READABLE CONTRACTS

### 94\. Contract directory

```text
receivables/contracts/
├── debtor.schema.json
├── debtor-profile.schema.json
├── receivable.schema.json
├── obligation.schema.json
├── receivable-classification.schema.json
├── credit-agreement.schema.json
├── credit-limit.schema.json
├── credit-exposure.schema.json
├── open-item.schema.json
├── debtor-transaction.schema.json
├── receipt.schema.json
├── allocation.schema.json
├── customer-credit.schema.json
├── ageing-policy.schema.json
├── ageing-result.schema.json
├── impairment-assessment.schema.json
├── provision-matrix.schema.json
├── loss-allowance.schema.json
├── collection-case.schema.json
├── payment-promise.schema.json
├── payment-arrangement.schema.json
├── restructuring.schema.json
├── dispute.schema.json
├── receivable-instrument.schema.json
├── credit-enhancement.schema.json
├── assignment.schema.json
├── netting-agreement.schema.json
├── write-off.schema.json
├── recovery.schema.json
├── accounting-fact.schema.json
├── committed-receipt.schema.json
├── reconciliation-result.schema.json
├── operation-outcome.schema.json
└── receivable-event.schema.json
```

Each schema must define versioning, scope, data types, validation, monetary precision, authority, state transitions, failure semantics and compatibility.

### PART LXIII — BOOK PROFILES

### 95\. Universal Book integration

```text
receivables/profiles/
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
├── government/
│   └── default.json
├── international/
│   └── default.json
└── custom/
```

Adding a Book type must not require rewriting Receivables.

Book profiles define applicable domain capabilities and policies. Monetization determines commercial feature entitlements.

### PART LXIV — TESTING AND VERIFICATION

### 96\. Test directory

```text
receivables/tests/
├── conformance/
├── integration/
├── debtors/
├── classification/
├── origination/
├── credit_terms/
├── credit_management/
├── open_items/
├── sales_ledger/
├── billing/
├── receipts/
├── allocation/
├── customer_credits/
├── ageing/
├── impairment/
│   ├── individual/
│   ├── collective/
│   ├── provision_matrix/
│   └── expected_credit_loss/
├── loss_allowances/
├── credit_monitoring/
├── collections/
├── payment_arrangements/
├── restructuring/
├── disputes/
├── charges/
├── instruments/
├── credit_enhancements/
├── assignments/
├── netting/
├── bad_debts/
├── recoveries/
├── legal/
├── currency/
├── intercompany/
├── public_sector/
├── accounting/
├── reconciliation/
├── continuous/
├── approvals/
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

### 97\. Benchmark directory

```text
receivables/benches/
├── debtor_lookup.rs
├── receivable_lookup.rs
├── open_item_query.rs
├── debtor_balance_projection.rs
├── receipt_allocation.rs
├── concurrent_allocation.rs
├── credit_exposure_query.rs
├── portfolio_ageing.rs
├── impairment_assessment.rs
├── collection_queue.rs
├── control_account_reconciliation.rs
├── historical_balance_query.rs
├── bulk_receivable_import.rs
├── bulk_receipt_import.rs
└── projection_rebuild.rs
```

### 98\. Mandatory acceptance criteria

| Scenario                              | Required outcome                             |
| ------------------------------------- | -------------------------------------------- |
| Duplicate invoice recognition         | Prevented                                    |
| Invalid monetary amount               | Explicit rejection                           |
| Unknown movement type                 | Validated extension or rejection             |
| Invalid due date                      | Explicit error                               |
| Repeated ageing calculation           | Identical result                             |
| Unknown impairment policy             | Explicit unresolved policy                   |
| Unknown risk grade                    | No silent default                            |
| Overlapping impairment assessments    | Prevent duplicate coverage                   |
| Negative allowance adjustment         | Balanced accounting reversal                 |
| Caller-supplied false control balance | Not accepted as authoritative                |
| Concurrent credit requests            | No unauthorised exposure breach              |
| Concurrent receipt allocations        | No excess allocation                         |
| Customer overpayment                  | Explicit credit classification               |
| Refund                                | Correct underlying financial treatment       |
| Partial write-off                     | Remaining obligation preserved               |
| Negative recovery                     | Rejected or processed as authorised reversal |
| Excess recovery receipt               | Explicit classification                      |
| Repeated recovery                     | No duplicate financial effect                |
| Disputed receivable                   | Separate dispute state                       |
| Restructured obligation               | Original history preserved                   |
| Multi-currency portfolio              | Currency-safe aggregation                    |
| Unconfirmed external payment          | No false settlement                          |
| Ledger timeout                        | Recoverable uncertain outcome                |
| Cross-Book access                     | Prevented unless authorised                  |
| Large debtor register                 | No silent truncation                         |
| Power failure                         | Recoverable state                            |
| Unsafe Rust                           | Prohibited                                   |
| Direct money transfer                 | Outside crate responsibility                 |

### PART LXV — FUNDAMENTAL GUARANTEES

### 99\. Engineering characteristics

| Guarantee         | Receivables interpretation                                   |
| ----------------- | ------------------------------------------------------------ |
| Atomicity         | Related obligation changes commit consistently               |
| Consistency       | Open items, allocations and recognised balances reconcile    |
| Isolation         | Concurrent operations cannot consume the same capacity twice |
| Durability        | Committed receivable state survives failure                  |
| Immutability      | Historical financial evidence remains traceable              |
| Determinism       | Identical snapshots produce equivalent results               |
| Idempotency       | Repeated operations do not duplicate effects                 |
| Traceability      | Every receivable traces to its economic origin               |
| Recoverability    | Interrupted operations safely resume or reconcile            |
| Confidentiality   | Debtor information remains protected                         |
| Accountability    | Decisions and adjustments have verifiable authority          |
| Reproducibility   | Historical balances and assessments can be reconstructed     |
| Sovereignty       | Local authorities retain control over their records          |
| Failure isolation | One organisation's failure does not compromise others        |

### PART LXVI — DOCUMENTATION

### 100\. Documentation directory

```text
receivables/docs/
├── architecture/
│   ├── overview.md
│   ├── domain-boundaries.md
│   ├── debtor-model.md
│   ├── receivable-model.md
│   ├── credit-management.md
│   ├── open-item-model.md
│   ├── sales-ledger-model.md
│   ├── settlement-model.md
│   ├── allocation-model.md
│   ├── ageing-model.md
│   ├── impairment-model.md
│   ├── expected-credit-loss.md
│   ├── collection-model.md
│   ├── restructuring-model.md
│   ├── write-off-model.md
│   ├── recovery-model.md
│   ├── accounting-integration.md
│   ├── control-account-reconciliation.md
│   ├── monetary-invariants.md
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

### 101\. Independent per-file design contracts

Every implementation file shall have a corresponding design contract containing:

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

No empty placeholder implementation shall be accepted.

The final documentation structure must comply with the applicable repository governance and `AGENTS.md` requirements.

### PART LXVII — CONSOLIDATED TARGET STRUCTURE

### 102\. Complete proposed Receivables crate

```text
rust/crates/domains/receivables/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── RECEIVABLES-DESIGN.md
├── CHANGELOG.md
├── contracts/
├── policies/
├── profiles/
├── standards/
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
│   ├── debtors/
│   ├── classification/
│   ├── origination/
│   ├── credit_terms/
│   ├── credit_management/
│   ├── open_items/
│   ├── sales_ledger/
│   ├── billing/
│   ├── receipts/
│   ├── allocation/
│   ├── customer_credits/
│   ├── ageing/
│   ├── impairment/
│   ├── loss_allowances/
│   ├── credit_monitoring/
│   ├── collections/
│   ├── payment_arrangements/
│   ├── restructuring/
│   ├── disputes/
│   ├── charges/
│   ├── instruments/
│   ├── credit_enhancements/
│   ├── assignments/
│   ├── netting/
│   ├── bad_debts/
│   ├── recoveries/
│   ├── legal/
│   ├── currency/
│   ├── intercompany/
│   ├── public_sector/
│   ├── accounting/
│   ├── reconciliation/
│   ├── continuous/
│   ├── forecasting/
│   ├── documents/
│   ├── reporting/
│   ├── analytics/
│   ├── signals/
│   ├── extraction/
│   ├── approvals/
│   ├── security/
│   ├── privacy/
│   ├── fraud_evidence/
│   ├── offline/
│   ├── distributed/
│   ├── concurrency/
│   ├── recovery/
│   ├── compliance/
│   ├── audit/
│   ├── policies/
│   ├── events/
│   ├── queries/
│   ├── self_service/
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

These directories represent logical responsibilities. Detailed implementation contracts must consolidate overlapping types, functions and policy definitions rather than creating unnecessary duplicate implementations.

### PART LXVIII — IMPLEMENTATION ROADMAP

### 103\. Dependency-first implementation sequence

* Repository reconciliation — Inspect all consumers, routes, persistence definitions and governing design documents.

* Correct existing defects — Fix unbalanced journal drafts, repeated ageing, refund inconsistencies and recovery validation.

* Foundation — Establish typed domain identifiers, exact amounts and operation contracts.

* Ledger integration — Replace independent financial authority with committed Ledger Core references.

* Canonical debtor register — Reconcile the existing separate debtor populations.

* Receivable origination — Implement validated obligation creation.

* Open items — Establish item-level settlement and historical reconstruction.

* Receipts and allocation — Implement atomic settlement capacity protection.

* Credit management — Implement credit terms, limits and exposure reservations.

* Ageing — Implement deterministic date-derived ageing.

* Impairment — Unify existing provision services and integrate authoritative ECL calculations.

* Loss allowances — Implement approved assessment recognition and rollforwards.

* Collections — Implement collection cases, disputes and payment arrangements.

* Write-offs and recoveries — Strengthen existing bad debt functionality.

* Advanced receivables — Implement instruments, assignments, restructuring and netting.

* Continuous reporting — Implement historical and real-time projections.

* Security and resilience — Verify offline, distributed and concurrent operation.

* Migration and compatibility — Preserve existing records and reconcile historical discrepancies.

* Production assurance — Complete conformance tests, benchmarks and independent file contracts.

* D4 assessment — Freeze only after implementation-readiness requirements are satisfied.

### PART LXIX — ULTIMATE CAPABILITIES

### 104\. Target characteristics

Universal receivables

Trade receivables

Non-trade receivables

Debtor administration

Credit management

Credit limits

Open-item accounting

Sales ledger

Receipt administration

Settlement allocation

Customer overpayments

Advance receipts

Dynamic ageing

Expected credit losses

Provision matrices

Individual impairment

Collective impairment

Loss allowances

Collections

Payment arrangements

Debt restructuring

Dispute management

Interest and penalties

Bills receivable

Notes receivable

Collateral integration

Credit insurance integration

Factoring

Receivable assignment

Netting

Bad debt write-offs

Bad debt recovery

Multi-currency

Multi-jurisdiction

Intercompany receivables

Government receivables

Continuous reporting

Historical reconstruction

Independent reconciliation

Exact arithmetic

Offline-first

Self-hostable

Federated

Distributed

Concurrent

Resilient

Recoverable

Idempotent

Deterministic

Privacy-first

Zero-trust integration

Auditable

OCR integration

Multimodal integration

Safe Rust

Non-custodial

These are proposed target capabilities, not a claim that they already exist.

### PART LXX — FINAL ARCHITECTURAL BOUNDARIES

### 105\. Responsibility summary

| Question                                 | Authoritative component             |
| ---------------------------------------- | ----------------------------------- |
| Who is the debtor?                       | Identity                            |
| What is owed?                            | Receivables                         |
| Why is it owed?                          | Receivables and originating domain  |
| When is it due?                          | Receivables                         |
| How much credit remains?                 | Receivables                         |
| How risky is the debtor?                 | Risk                                |
| How is expected loss calculated?         | Authoritative calculations and Risk |
| What impairment should be recognised?    | Accounting                          |
| Which receipt settles which obligation?  | Receivables                         |
| Was money actually received?             | Authoritative settlement evidence   |
| What is the committed financial balance? | Ledger Core                         |
| How is the control account reconciled?   | Ledger Services                     |
| What should be collected next?           | Receivables and Intelligence        |
| How are documents rendered?              | Documents                           |
| How are records protected?               | Security                            |
| How are workloads executed?              | Runtime                             |
| Who transfers the money?                 | External financial institutions     |

Receivables owns debtor obligations and their operational lifecycle. Ledger Core owns financial truth. Accounting owns financial recognition. Ledger Services owns general ledger integration and control-account reconciliation.

### PART LXXI — FINAL REPOSITORY ASSESSMENT

### 106\. Verification status

| Requirement                                    | Status        |
| ---------------------------------------------- | ------------- |
| Existing Receivables directory                 | Verified      |
| Existing package manifest                      | Inspected     |
| Existing lib.rs                                | Inspected     |
| Existing sales_ledger.rs                       | Inspected     |
| Existing bad_debts.rs                          | Inspected     |
| Existing provision.rs production functions     | Inspected     |
| Existing doubtful.rs production functions      | Inspected     |
| Existing rates.rs                              | Inspected     |
| Ledger Services control-account implementation | Inspected     |
| Payables directory                             | Verified      |
| Existing defects                               | Identified    |
| Expanded architecture                          | Specified     |
| Non-duplication boundaries                     | Proposed      |
| Complete calculation ownership reconciliation  | Outstanding   |
| Complete database and API reconciliation       | Outstanding   |
| Independent per-file design contracts          | Outstanding   |
| Implementation                                 | Not performed |
| Compilation and testing                        | Not performed |
| D4 readiness freeze                            | Outstanding   |

### 107\. Final recommendation

Retain the existing Receivables crate and strengthen it.

```text
rust/crates/
├── common/
│   └── Shared authoritative primitives
│
├── calculations/
│   └── Reusable mathematical computations
│
├── kernel/
│   ├── ledger-core/
│   │   └── Authoritative financial transactions
│   └── ledger-services/
│       └── Ledger integration and reconciliation
│
└── domains/
    ├── accounting/
    │   └── Financial recognition and measurement
    ├── payables/
    │   └── Creditor obligations
    └── receivables/
        └── Complete debtor obligation lifecycle
```

The most urgent issue is not adding more features. It is correcting the existing financial inconsistencies, consolidating the separate debtor and impairment registers, and ensuring that every recognised receivable movement is connected to authoritative Ledger Core evidence.

I inspected the actual repository at commit `b0653bb767105c98ad543110ab81a63cb741955c`. However, I have not exhaustively inspected every neighbouring crate, calculation implementation, database definition, API consumer or governance document. Some source test output was truncated during retrieval, and tests have not been executed.

The proposed architecture therefore represents a comprehensive crate-level design targeting D4, not a completed D4 freeze. No repository files have been modified.

Once implemented and independently verified, Vimbai Receivables should support everything from a single personal debt recorded offline to globally distributed receivable portfolios, without duplicating Ledger Core or compromising Vimbai's financial integrity, sovereignty and non-custodial principles.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 092 implementation handoff reconciliation.** Model USD40, USD25 and zero on separate durable recognition and application receipts. See [operation contracts](../../../../review/BATCH-092-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-092-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 090 implementation handoff reconciliation.** Do not repurpose the legacy debtor refund movement to settle a cash-sale refund payable. See [operation contracts](../../../../review/BATCH-090-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-090-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 073 implementation handoff reconciliation.** Distinguish overdue, allowance estimate, posted allowance, authorized write-off and realized cash recovery; neither aging nor provision changes gross AR. See [operation contracts](../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 068 implementation handoff reconciliation.** Due schedule or generated draft does not create an open item; only qualified issue and owner admission can affect scoped AR. See [operation contracts](../../../../review/BATCH-068-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-068-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 067 implementation handoff reconciliation.** Keep pre-invoice customer deposits as independently evidenced scoped lots, distinct from credit notes and earned revenue. See [operation contracts](../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 066 implementation handoff reconciliation.** Company A open item remains authoritative in its own Book with scoped revisions and receipt allocation; group match is not a write. See [operation contracts](../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 063 implementation handoff reconciliation.** Carry qualified open items with stable predecessor IDs and values; opening control and subsidiary representations must not post twice. See [operation contracts](../../../../review/BATCH-063-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-063-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 061 implementation handoff reconciliation.** Require scoped aged and open-item reconciliation at the fiscal cutoff, preserving foreign-currency face and carrying values separately. See [operation contracts](../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 059 implementation handoff reconciliation.** Recognized buyer receivable and allocation are independently qualified; use explicit scope, caps and lineage. See [operation contracts](../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** Version and atomically consume receipt valuation capacity and open invoice amount; exact remainder is unapplied valuation, not vendor fee or gain. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** Provider dispute or bank debit does not by itself open customer AR. Qualified commercial case and owner receipt are independently required. See [operation contracts](../../../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** Tender observation advances receivable allocation only through qualified owner action; bank settlement evidence cannot consume the same customer tender twice. See [operation contracts](../../../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** Keep AR and supplier AP separately keyed, including same display counterparty. Neither a customer receipt nor common party alone authorizes cross-role netting. See [operation contracts](../../../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** An approved reservation or shipment cannot establish customer debt, allocation or payment. Only separately qualified AR action affects balance. See [operation contracts](../../../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Qualified customer credit, allocation to open AR and cash refund discharge are independent owner facts and cannot consume the same capacity twice. See [operation contracts](../../../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** Transfer original receivable, allocation and remaining lineage without double subtraction or recognition. Read overlays may label incomplete provenance without altering owner state. See [operation contracts](../../../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** Reduce an outstanding receivable only by a qualified owner allocation or separately typed applicable credit/write-off. A provider credit and an outstanding amount are independent facts. See [operation contracts](../../../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Show confirmed customer credit, unresolved pending amounts and their dates/cuts distinctly. Daily close does not settle debts, post receipts, or silently offset unrelated account balances. See [operation contracts](../../../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 042 reconciliation.** Added 23 [path-mapped candidate designs](../../../../review/BATCH-042-EXACT-DESIGN-INDEX.md) and a separate [synthetic acceptance register](../../../../review/BATCH-042-ACCEPTANCE-INDEX.md). AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. Readiness remains NotRun until existing behavior and target acceptance are checked. Existing master content is retained verbatim.

**Batch 113 reconciliation.** Keep credit, refund, payment observation, application and liability effect distinct; preserve original posted and historical classifications. See [depth review](../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md).


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns evidence of balances, application, allowance and recovery.

# Does not own

This file does not own adjacent domain decisions or independent ledger commitment.

# Invariants

Observed pinned source `rust/crates/domains/receivables/src/sales_ledger.rs:184` (`pub fn list_debtors(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Value, StoreError> {`): The receivable ledger exposes a distinct scoped debtor listing independently of provisions and bad debt records.

Revision 57 source observation at 2187ba166dcc (blob a366ea3ed98ee5e41ef849318b86a381d814cad6): The crate separates sales control, debt recovery and provision functions.

Proposed qualified behavior: Connect immutable invoice claims, exact applied state and Accounting/Ledger evidence through separate owners; do not use allowance as an adjustment to cash or amount owed.

Revision 47 source observation at 2187ba166dcc (blob a366ea3ed98ee5e41ef849318b86a381d814cad6): Existing compiled receivables contain sales ledger and allowance modules.

Proposed protected behavior: Preserve immutable issued obligation; separate allowance, write-off, receipt application and later recovery.

Revision 24 source observation at 2187ba166dcc (blob a366ea3ed98ee5e41ef849318b86a381d814cad6): The pinned crate maintains debtor transactions and provisioning records as well as display reconciliation.

Proposed protected behavior: A qualified receivable is recognized from an approved commercial edition and durable accounting evidence. Apply external receipts and credit notes only within their exact capacity and scoped currency. Allowance affects carrying estimates but not what the customer owes. Write-off and recovery require independent authorization and cannot silently reopen an old debt.

Keep existing compatibility data and distinguish actual observations from proposed effects.

Reconciliation rule: Preserve debtor list identity and source cut independently from credit estimation and application records; listing debtor does not imply all outstanding items are known.

# Integration

```text
verified scope, exact values and owner evidence
   ↓
invoicing, receivables or accounting owner module
   ↓
authorized consumer
```

# Scalability

No semantic limit is imposed on eligible record counts or amount precision. Bound staged working sets and concurrent operations.

# Determinism

Use immutable source revisions and deterministic ordering.

# Resource safety

Use Safe Rust and native concurrency; release allocations and transaction resources on failure.

# Errors

Distinguish invalid, refused, conflict, incomplete and unknown.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Protected representation: Persist debtor, related invoice edition, allocation sequence and exact recognized, applied, unapplied, written-off and recovery values.

Keep exact Money, scoped IDs and versioned receipt types.

# Testing

File-specific proposed acceptance (NotRun): Given two fake debtor rows and missing item evidence for one, list both debtors with independently qualified item completeness.

Proposed acceptance IDs IRX02, IRX03, IRX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OS07, OS10, OS12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IC06, IC11, IC12, IC13, IC14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Preserve existing compatibility tests; new readiness cases are NotRun.


---

[Original pinned companion retained verbatim above.]

### Revision 81: Evidence-qualified open items and receipt application

**Status:** proposed; SP81 acceptance cases NotRun. Keep compatibility outputs independently labeled.

- Use scoped (Book, debtor, native currency, invoice/instalment, receipt identity, original operation) and pin quantity, exact monetary values, policy and revisions. Register and verify a receipt independently of applying it. A verified unapplied USD 30 against a USD 100 invoice leaves USD 100 outstanding; only committed application changes it to USD 70. Where Accounting is the governing basis, obtain the separately committed posting witness before claiming posted status.
- Under one transaction enforce evidence consumption, expected receipt and open-item capacity, holds and scope, then record applications and original outcome. If backend lacks the guarantee, decline qualified writes before effects; do not use local read then update as transactional proof. Equivalent replay returns original; changed digest conflicts; timeout triggers lookup of original operation. Reversal is linked and restores just the affected amount once, retaining original history.
- Ageing uses explicit calendar/cut and pinned comparable basis. Undated and disputed amounts stay separate, and same-date ties use stable IDs. Introduce read-only typed projections and compatibility tests before enabling writers. During import, keep rows staged until identities, links, exact monetary values and coverage reconcile; totals alone cannot prove correct debtor mapping.

## Rev158: Receivables file-level implementation readiness

The pinned map contains 1,319 Rust paths. This overlay adds the remaining 1,252 colocated contracts and preserves original source and design content. [Acceptance and compatibility](RECEIVABLES-ACCEPTANCE-158.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.
