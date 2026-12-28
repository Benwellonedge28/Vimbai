**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI PAYABLES

### Comprehensive domain architecture and engineering design specification

Target directory: `rust/crates/domains/payables/` Package: `vimbai_service_payables` Target readiness: D4 — implementation readiness Implementation language: Safe Rust Architecture: Offline-first, modular, distributed, federated, resilient, concurrent, secure and globally applicable. Implementation strategy: Expand and strengthen the existing crate without introducing a separate V2 or duplicating Ledger Core.

### PART I — REPOSITORY VERIFICATION

### 1\. Existing repository structure

I inspected the actual Vimbai repository through the Repository Manager.

Verified commit:

`e793e8ed77231dc7e20cb2d3128fe283f96c45cc`

[View the verified Payables crate](https://github.com/Benwellonedge28/Vimbai/tree/e793e8ed77231dc7e20cb2d3128fe283f96c45cc/rust/crates/domains/payables)

```text
rust/crates/domains/payables/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── expenses.rs
    └── purchases_ledger.rs
```

### 52,584 bytes

Existing Rust source code

purchases_ledger.rs

36,494 bytes

expenses.rs

15,214 bytes

lib.rs

876 bytes

The crate already implements two services:

| Existing service                 | Responsibility                                                                |
| -------------------------------- | ----------------------------------------------------------------------------- |
| Purchases ledger control service | Creditor transactions, creditor balances, control accounts and reconciliation |
| Expense tracking service         | Employee expense claims, approvals, rejections and summaries                  |

The expanded crate shall preserve both services while transforming Payables into a comprehensive financial obligation and accounts payable management domain.

### 2\. Existing package manifest

```toml
[package]
name = "vimbai_service_payables"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The existing package name shall be preserved.

The crate already enforces:

```rust
#![forbid(unsafe_code)]
```

### 3\. Existing architectural intent

The actual `lib.rs` establishes that:

* Creditor balances are replayed from creditor transactions.

* Employee expense claims have their own lifecycle and records.

* Expense claims and creditor transactions are deliberately separated.

* All records are stored through the database adapter.

* Records are scoped to the caller's Book.

The separation between an expense claim and a recognised financial liability is appropriate and must be retained.

However, creditor transaction records must not evolve into an independent financial ledger competing with `ledger_core`.

### 4\. Existing public function inventory

### 4.1 Purchases ledger

`src/purchases_ledger.rs`

```rust
pub fn record_transaction(...)
pub fn purchases_control_summary(...)
pub fn list_creditors(...)
pub fn creditor_account(...)
pub fn purchases_reconcile(...)
pub fn due_plan(...)
```

Existing functionality includes creditor account balances, purchase invoices, debit notes, payments, refunds, discounts, historical account views, reconciliation and payment-due planning.

### 4.2 Expenses

`src/expenses.rs`

```rust
pub fn claim_expense(...)
pub fn list_expense_claims(...)
pub fn approve_expense(...)
pub fn reject_expense(...)
pub fn expense_summary(...)
```

Existing functionality includes expense submission, category validation, approval, rejection, filtered listing and expense summaries.

### 5\. Identified limitations

The source contains several legacy behaviours explicitly preserved by existing tests.

| Existing behaviour                                              | Required improvement                                                |
| --------------------------------------------------------------- | ------------------------------------------------------------------- |
| Creditor transactions retrieved with a fixed 2,000-record limit | Complete, paginated and indexed queries                             |
| Expense listing limited to 1,000 records                        | Configurable resource limits and cursor pagination                  |
| Expense summaries calculated from a limited listing             | Complete authoritative aggregates                                   |
| Nine predefined expense categories                              | Extensible, versioned expense classifications                       |
| Unknown creditor transaction types accepted with zero movement  | Reject unsupported financial operations                             |
| Discounts recorded without reducing balances                    | Apply validated discount recognition and allocation                 |
| Refunds assigned a single negative movement                     | Distinguish refund direction and underlying obligation              |
| Control account summary uses selected transaction types         | Reconcile all recognised movements against the authoritative ledger |
| Differences below one cent treated as reconciled                | Exact reconciliation with separately reported policy tolerances     |
| Invalid stored amounts can become zero                          | Explicit errors and data-integrity investigation                    |
| Creditor balances replayed from domain records                  | Ledger-backed open-item projections                                 |
| Oldest invoices cleared first by due planning                   | Explicit allocation, with FIFO as an optional policy                |
| Missing transaction dates accepted in legacy records            | Mandatory effective dates for new financial operations              |
| Expense approval and rejection are basic status operations      | Authorised, versioned lifecycle transitions                         |

These behaviours must not simply be deleted. Existing consumers, persisted records and compatibility tests must be reconciled before migration.

### PART II — PURPOSE AND DOMAIN OWNERSHIP

### 6\. Fundamental purpose

Vimbai Payables shall manage the complete lifecycle of economic obligations owed by an individual, household, business, organisation, government or other accounting entity.

It shall answer:

* Who does the entity owe?

* How much does the entity owe?

* Why does the obligation exist?

* When does it become payable?

* What supporting evidence exists?

* Has the obligation been approved?

* Has it been recognised in Accounting?

* Has it been partially or fully settled?

* Are there disputed, overdue or unrecognised obligations?

* Do outstanding obligations reconcile with the authoritative financial ledger?

Payables shall become the authoritative domain for payable obligation administration, while Ledger Core remains the authoritative financial transaction engine.

### 7\. Supported economic obligations

| Category                     | Examples                                      |
| ---------------------------- | --------------------------------------------- |
| Trade payables               | Supplier invoices, merchandise purchases      |
| Service payables             | Professional services, maintenance            |
| Household payables           | Electricity, water, rent, subscriptions       |
| Personal payables            | Personal bills and outstanding obligations    |
| Employee payables            | Approved expense reimbursements               |
| Contractor payables          | Contractor invoices and approved claims       |
| Government payables          | Approved expenditure obligations              |
| Capital expenditure payables | Machinery and equipment purchases             |
| Accrued liabilities          | Services received but not yet invoiced        |
| Intercompany payables        | Obligations between related entities          |
| Retention payables           | Amounts withheld under contracts              |
| Recurring payables           | Rent, subscriptions and periodic bills        |
| Supplier advances            | Prepayments awaiting application              |
| Refund entitlements          | Amounts recoverable from suppliers            |
| Disputed payables            | Obligations undergoing resolution             |
| Foreign currency payables    | International supplier obligations            |
| Conditional payables         | Obligations subject to contractual conditions |

Not every obligation shall automatically qualify for financial recognition. Accounting must determine whether recognition criteria have been satisfied.

### 8\. Supported Books and entities

The crate shall serve:

* Personal and household Books.

* Community Books.

* Sole traders and partnerships.

* Micro, small and medium enterprises.

* Large companies and multinational corporations.

* Non-profit organisations.

* Educational and healthcare institutions.

* Financial institutions.

* Local authorities and governments.

* International organisations.

* Independently self-hosted and federated organisations.

The same underlying domain shall support all these entities without requiring separate Payables implementations.

### PART III — NON-DUPLICATION ARCHITECTURE

### 9\. Responsibility boundaries

| Component           | Authoritative responsibility                               |
| ------------------- | ---------------------------------------------------------- |
| ledger_core         | Financial transactions, balances and ledger integrity      |
| ledger-services     | Ledger operations and account-purpose resolution           |
| Accounting          | Recognition, measurement, posting and financial statements |
| Payables            | Obligations, open items, allocations and payable lifecycle |
| Invoicing           | Invoice documents and invoice lifecycle                    |
| Procurement         | Purchase requisitions, orders and procurement workflows    |
| Inventory           | Goods receipts, quantities and inventory movements         |
| Assets              | Asset recognition and asset lifecycle                      |
| Costing             | Cost measurement and allocation                            |
| Budgeting           | Budget availability and expenditure control                |
| Treasury            | Liquidity, cash management and settlement evidence         |
| Finance             | Financing and general financial analysis                   |
| Receivables         | Amounts owed to the entity                                 |
| Payroll             | Payroll calculations and employment obligations            |
| Taxation            | Tax calculations and statutory tax obligations             |
| Equity              | Capital and ownership-related financial interests          |
| Partnerships        | Partner contractual entitlements                           |
| NPO                 | Fund and donor restrictions                                |
| Documents           | Document storage, generation and rendering                 |
| Multimodal and OCR+ | Document extraction and recognition                        |
| Identity            | Authoritative identities                                   |
| Security            | Security decisions and enforcement                         |
| RBAC and ABAC       | Access authorisation                                       |
| Compliance          | Regulatory requirements                                    |
| Risk                | Risk assessment                                            |
| Audit               | Independent financial assurance                            |
| Intelligence        | General intelligence and recommendations                   |
| Runtime             | Execution, scheduling and resource management              |
| Database adapters   | Persistence and transaction isolation                      |
| Offline Sync        | Synchronisation and replication                            |
| Application         | Cross-domain orchestration                                 |
| Common              | Shared types and monetary representation                   |

These are target ownership boundaries. The exact package names and dependency directions of neighbouring components require repository-wide reconciliation.

### 10\. Architectural model

Individuals · Households · Businesses · Governments

Application orchestration

Invoicing

Procurement

Expenses

Inventory

Documents

OCR+

### Vimbai Payables

Creditor relationships

Obligations and open items

Invoice matching and validation

Expense claims and reimbursements

Payment terms and due planning

Settlement allocation and reconciliation

Disputes, adjustments and recoveries

Accounting

Treasury

Taxation

Budgeting

Compliance

Security

Ledger Core

Authoritative financial transaction integrity

Common · Database · Runtime · Synchronisation

This diagram describes logical collaboration, not permission for unrestricted domain-to-domain imports.

### PART IV — CRATE DIRECTORY STRUCTURE

### 11\. Root directory

```text
rust/crates/domains/payables/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── PAYABLES-DESIGN.md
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

### 12\. Foundation, models and contracts

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── payable_context.rs
│   ├── book_context.rs
│   ├── organisation_context.rs
│   ├── effective_date.rs
│   ├── version.rs
│   ├── provenance.rs
│   ├── invariants.rs
│   └── validation.rs
│
├── model/
│   ├── mod.rs
│   ├── creditor.rs
│   ├── obligation.rs
│   ├── open_item.rs
│   ├── payable_document.rs
│   ├── payment_terms.rs
│   ├── instalment.rs
│   ├── expense_claim.rs
│   ├── allocation.rs
│   ├── adjustment.rs
│   ├── settlement.rs
│   ├── dispute.rs
│   └── reconciliation.rs
│
└── contracts/
    ├── mod.rs
    ├── commands.rs
    ├── queries.rs
    ├── repository.rs
    ├── accounting_provider.rs
    ├── invoice_provider.rs
    ├── procurement_provider.rs
    ├── receipt_provider.rs
    ├── settlement_provider.rs
    ├── identity_provider.rs
    ├── tax_provider.rs
    ├── policy_provider.rs
    ├── evidence_provider.rs
    └── operation_outcome.rs
```

Shared types must be defined once. Other modules shall consume these models rather than create incompatible representations.

### PART V — CREDITOR MANAGEMENT

### 13\. Creditor registry

```text
src/creditors/
├── mod.rs
├── creditor_registry.rs
├── creditor_reference.rs
├── creditor_profile.rs
├── creditor_status.rs
├── creditor_classification.rs
│
├── relationships/
│   ├── mod.rs
│   ├── supplier_relationship.rs
│   ├── contractor_relationship.rs
│   ├── employee_relationship.rs
│   ├── related_party_relationship.rs
│   ├── government_relationship.rs
│   └── custom_relationship.rs
│
├── accounts/
│   ├── mod.rs
│   ├── creditor_account_binding.rs
│   ├── control_account_binding.rs
│   ├── currency_account_binding.rs
│   ├── opening_position_binding.rs
│   └── creditor_account_status.rs
│
├── terms/
│   ├── mod.rs
│   ├── agreed_payment_terms.rs
│   ├── creditor_credit_terms.rs
│   ├── discount_agreement.rs
│   ├── settlement_preferences.rs
│   ├── retention_agreement.rs
│   └── terms_history.rs
│
└── lifecycle/
    ├── mod.rs
    ├── creditor_activation.rs
    ├── creditor_suspension.rs
    ├── creditor_merge_binding.rs
    ├── creditor_closure.rs
    └── creditor_history.rs
```

Payables shall own creditor-specific financial relationships, not duplicate the authoritative identity, supplier or counterparty registry.

Changes to supplier settlement details must require appropriate independent verification.

### PART VI — PAYABLE OBLIGATIONS

### 14\. Obligation management

```text
src/obligations/
├── mod.rs
├── obligation_registry.rs
├── obligation_reference.rs
├── obligation_definition.rs
├── obligation_status.rs
├── obligation_source.rs
│
├── classifications/
│   ├── mod.rs
│   ├── trade_payable.rs
│   ├── non_trade_payable.rs
│   ├── expense_payable.rs
│   ├── accrued_payable.rs
│   ├── contractor_payable.rs
│   ├── intercompany_payable.rs
│   ├── retention_payable.rs
│   ├── recurring_payable.rs
│   └── custom_obligation.rs
│
├── creation/
│   ├── mod.rs
│   ├── obligation_request.rs
│   ├── source_validation.rs
│   ├── creditor_validation.rs
│   ├── obligation_amount.rs
│   ├── currency_validation.rs
│   ├── obligation_evidence.rs
│   └── duplicate_obligation_guard.rs
│
├── recognition/
│   ├── mod.rs
│   ├── recognition_request.rs
│   ├── recognition_eligibility.rs
│   ├── accounting_policy_binding.rs
│   ├── committed_recognition.rs
│   ├── rejected_recognition.rs
│   └── uncertain_recognition.rs
│
└── lifecycle/
    ├── mod.rs
    ├── obligation_submission.rs
    ├── obligation_validation.rs
    ├── obligation_approval.rs
    ├── obligation_activation.rs
    ├── obligation_amendment.rs
    ├── obligation_suspension.rs
    ├── obligation_cancellation.rs
    └── obligation_closure.rs
```

### 15\. Obligation lifecycle

Draft

Potential obligation recorded

Submitted

Supporting information provided

Validated

Source, creditor and amount checked

Approved

Required authorisation obtained

Recognised

Accounting recognition confirmed

Outstanding

Recognised amount remains payable

Partially settled

Some obligation remains outstanding

Settled

All applicable amounts discharged

Closed

Reconciliation completed

This is an illustrative successful lifecycle. Recognition, approval, dispute, settlement and reconciliation shall be represented as related but independent state dimensions.

For example, an obligation may require accounting recognition before an internal payment approval has been granted.

### PART VII — PURCHASES LEDGER CONTROL

### 16\. Expand existing `purchases_ledger.rs`

```text
src/purchases_ledger/
├── mod.rs
├── purchases_context.rs
├── creditor_transaction_reference.rs
├── movement_classification.rs
├── transaction_history.rs
│
├── accounts/
│   ├── mod.rs
│   ├── creditor_account.rs
│   ├── creditor_position.rs
│   ├── creditor_statement.rs
│   ├── opening_balance_binding.rs
│   ├── closing_balance_binding.rs
│   └── historical_balance_binding.rs
│
├── movements/
│   ├── mod.rs
│   ├── purchase_invoice_binding.rs
│   ├── debit_note_binding.rs
│   ├── credit_note_binding.rs
│   ├── payment_binding.rs
│   ├── refund_binding.rs
│   ├── discount_binding.rs
│   ├── adjustment_binding.rs
│   ├── reversal_binding.rs
│   └── foreign_exchange_binding.rs
│
├── control/
│   ├── mod.rs
│   ├── control_account_reference.rs
│   ├── control_account_summary.rs
│   ├── movement_summary.rs
│   ├── control_account_binding.rs
│   ├── subledger_position.rs
│   └── control_reconciliation.rs
│
└── projections/
    ├── mod.rs
    ├── creditor_balance_projection.rs
    ├── creditor_history_projection.rs
    ├── committed_transaction_binding.rs
    ├── projection_checkpoint.rs
    ├── projection_freshness.rs
    └── projection_rebuild.rs
```

### 16.1 Authoritative ledger principle

The purchases ledger shall become a domain-specific, reconstructible subledger projection backed by committed financial records.

It shall not implement another:

* Double-entry posting engine.

* General ledger.

* Financial transaction store.

* Independent authoritative balance system.

* Ledger consensus mechanism.

* Financial transaction reversal engine.

### 16.2 Existing movement correction

The existing implementation accepts some transaction types that produce no financial movement.

The expanded implementation must distinguish the actual economic effect of each operation.

| Operation                      | Typical payable effect                                                |
| ------------------------------ | --------------------------------------------------------------------- |
| Supplier invoice               | Increases recognised liability                                        |
| Payment applied to invoice     | Reduces outstanding liability                                         |
| Supplier credit note           | Reduces applicable liability                                          |
| Recognised settlement discount | Reduces applicable liability                                          |
| Supplier refund received       | Depends on the underlying advance or credit                           |
| Payment reversal               | Restores applicable outstanding liability                             |
| Foreign exchange adjustment    | Changes functional-currency carrying amount                           |
| Reclassification               | Changes account classification without necessarily changing the total |
| Disputed invoice               | Does not automatically extinguish the liability                       |

Movement direction must be determined by validated accounting facts, not an unrestricted string supplied by a caller.

### PART VIII — OPEN-ITEM MANAGEMENT

### 17\. Open-item subsystem

```text
src/open_items/
├── mod.rs
├── open_item_registry.rs
├── open_item_reference.rs
├── open_item_status.rs
├── obligation_binding.rs
├── committed_amount_binding.rs
│
├── positions/
│   ├── mod.rs
│   ├── original_amount.rs
│   ├── outstanding_amount.rs
│   ├── allocated_amount.rs
│   ├── disputed_amount.rs
│   ├── reserved_amount.rs
│   ├── retained_amount.rs
│   └── unapplied_amount.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── open_item_creation.rs
│   ├── partial_clearance.rs
│   ├── full_clearance.rs
│   ├── reopening.rs
│   ├── cancellation_binding.rs
│   └── historical_position.rs
│
└── reconciliation/
    ├── mod.rs
    ├── open_item_reconciliation.rs
    ├── allocation_reconciliation.rs
    ├── ledger_position_binding.rs
    └── discrepancy_evidence.rs
```

Every open item must trace to a recognised obligation and its authoritative accounting evidence.

An item shall not be closed merely because a payment has been proposed.

### PART IX — SUPPLIER INVOICE INTAKE

### 18\. Invoice integration

```text
src/invoice_intake/
├── mod.rs
├── invoice_reference.rs
├── invoice_source.rs
├── intake_request.rs
├── intake_status.rs
│
├── channels/
│   ├── mod.rs
│   ├── manual_entry.rs
│   ├── electronic_invoice_binding.rs
│   ├── document_upload_binding.rs
│   ├── email_intake_binding.rs
│   ├── supplier_portal_binding.rs
│   ├── structured_import_binding.rs
│   └── multimodal_binding.rs
│
├── validation/
│   ├── mod.rs
│   ├── invoice_identity.rs
│   ├── supplier_identity_binding.rs
│   ├── invoice_date.rs
│   ├── invoice_amount.rs
│   ├── invoice_currency.rs
│   ├── invoice_line_validation.rs
│   ├── tax_validation_binding.rs
│   ├── supporting_evidence.rs
│   └── duplicate_invoice_detection.rs
│
└── processing/
    ├── mod.rs
    ├── intake_preview.rs
    ├── invoice_acceptance.rs
    ├── invoice_rejection.rs
    ├── exception_routing.rs
    ├── obligation_creation.rs
    └── intake_reconciliation.rs
```

Payables shall not implement OCR, PDF parsing, electronic invoice rendering or a second invoice-document engine.

It consumes structured invoice information from the authoritative components.

### PART X — PURCHASE MATCHING

### 19\. Matching subsystem

```text
src/matching/
├── mod.rs
├── matching_context.rs
├── matching_request.rs
├── matching_policy.rs
├── matching_result.rs
│
├── methods/
│   ├── mod.rs
│   ├── two_way_matching.rs
│   ├── three_way_matching.rs
│   ├── four_way_matching.rs
│   ├── service_matching.rs
│   ├── milestone_matching.rs
│   ├── contract_matching.rs
│   └── custom_matching.rs
│
├── evidence/
│   ├── mod.rs
│   ├── purchase_order_binding.rs
│   ├── goods_receipt_binding.rs
│   ├── service_acceptance_binding.rs
│   ├── inspection_binding.rs
│   ├── contract_binding.rs
│   └── invoice_binding.rs
│
├── comparisons/
│   ├── mod.rs
│   ├── quantity_comparison.rs
│   ├── price_comparison.rs
│   ├── currency_comparison.rs
│   ├── tax_comparison.rs
│   ├── delivery_comparison.rs
│   ├── duplicate_line_detection.rs
│   └── tolerance_evaluation.rs
│
└── exceptions/
    ├── mod.rs
    ├── quantity_mismatch.rs
    ├── price_mismatch.rs
    ├── missing_receipt.rs
    ├── missing_purchase_order.rs
    ├── unmatched_invoice.rs
    ├── partial_match.rs
    ├── exception_approval.rs
    └── matching_reconciliation.rs
```

### 20\. Three-way matching

Purchase order

100 units × $10

Goods received

100 units

Supplier invoice

$1,000

Matching successful

Eligible for further validation and recognition

Four-way matching additionally incorporates inspection or quality-acceptance evidence.

Matching requirements shall depend on the organisation, purchase type, contract and applicable policies.

A household electricity bill, for example, must not require a purchase order merely because a manufacturing company uses three-way matching.

### PART XI — EXPENSE MANAGEMENT

### 21\. Expand existing `expenses.rs`

```text
src/expenses/
├── mod.rs
├── expense_registry.rs
├── expense_reference.rs
├── expense_context.rs
├── expense_status.rs
├── expense_classification.rs
│
├── claims/
│   ├── mod.rs
│   ├── claim_creation.rs
│   ├── claim_submission.rs
│   ├── claim_line.rs
│   ├── claim_amendment.rs
│   ├── claim_withdrawal.rs
│   ├── claim_correction.rs
│   └── claim_history.rs
│
├── categories/
│   ├── mod.rs
│   ├── category_registry.rs
│   ├── category_definition.rs
│   ├── travel_expense.rs
│   ├── accommodation_expense.rs
│   ├── meal_expense.rs
│   ├── transport_expense.rs
│   ├── communication_expense.rs
│   ├── office_expense.rs
│   ├── entertainment_expense.rs
│   ├── medical_expense_binding.rs
│   └── custom_category.rs
│
├── evidence/
│   ├── mod.rs
│   ├── receipt_binding.rs
│   ├── invoice_binding.rs
│   ├── travel_evidence.rs
│   ├── mileage_evidence.rs
│   ├── missing_receipt_declaration.rs
│   ├── document_verification.rs
│   └── duplicate_receipt_detection.rs
│
├── validation/
│   ├── mod.rs
│   ├── claimant_validation.rs
│   ├── amount_validation.rs
│   ├── expense_date_validation.rs
│   ├── business_purpose_validation.rs
│   ├── expense_policy_validation.rs
│   ├── budget_binding.rs
│   ├── tax_binding.rs
│   └── duplicate_claim_detection.rs
│
├── approvals/
│   ├── mod.rs
│   ├── approval_request.rs
│   ├── approval_binding.rs
│   ├── partial_approval.rs
│   ├── claim_rejection.rs
│   ├── rejection_reason.rs
│   ├── resubmission.rs
│   └── approval_history.rs
│
├── reimbursements/
│   ├── mod.rs
│   ├── reimbursement_entitlement.rs
│   ├── approved_amount.rs
│   ├── non_reimbursable_amount.rs
│   ├── obligation_creation.rs
│   ├── settlement_binding.rs
│   ├── partial_reimbursement.rs
│   └── reimbursement_reconciliation.rs
│
└── summaries/
    ├── mod.rs
    ├── expense_summary.rs
    ├── category_summary.rs
    ├── claimant_summary.rs
    ├── approval_summary.rs
    ├── reimbursement_summary.rs
    └── historical_summary.rs
```

### 22\. Expense claim lifecycle

Expense incurred

Claimant obtains supporting evidence

Claim submitted

Receipts and business purpose provided

Policy validation

Eligibility and duplicate checks

Approval

Authorised amount established

Payable recognition

Accounting records applicable liability

Reimbursement

External settlement evidence obtained

Reconciliation

Claim and financial records agree

An approved expense claim must not automatically be marked reimbursed.

A rejected claim must not automatically reverse an independently recognised legal obligation.

### PART XII — TRAVEL AND EMPLOYEE ADVANCES

### 23\. Expense-related advances

```text
src/employee_advances/
├── mod.rs
├── advance_reference.rs
├── advance_request.rs
├── advance_purpose.rs
├── advance_approval_binding.rs
├── advance_settlement_binding.rs
├── advance_balance_binding.rs
├── expense_application.rs
├── unused_advance_return.rs
├── excess_expense_entitlement.rs
├── outstanding_advance.rs
└── advance_reconciliation.rs
```

### 24\. Travel expense entitlements

```text
src/travel_expenses/
├── mod.rs
├── travel_authorisation_binding.rs
├── travel_claim.rs
├── itinerary_binding.rs
├── mileage_entitlement.rs
├── per_diem_entitlement.rs
├── accommodation_entitlement.rs
├── incidental_expenses.rs
├── travel_advance_binding.rs
├── policy_rate_binding.rs
└── travel_reconciliation.rs
```

Rates, mileage allowances and per diem rules shall be versioned and configurable.

General travel booking, payroll and employee administration remain outside Payables.

### PART XIII — PAYMENT TERMS

### 25\. Payment terms subsystem

```text
src/payment_terms/
├── mod.rs
├── terms_registry.rs
├── terms_definition.rs
├── terms_version.rs
├── terms_resolution.rs
│
├── methods/
│   ├── mod.rs
│   ├── immediate_payment.rs
│   ├── net_days.rs
│   ├── fixed_due_date.rs
│   ├── end_of_month.rs
│   ├── instalment_terms.rs
│   ├── milestone_terms.rs
│   ├── conditional_terms.rs
│   └── custom_terms.rs
│
├── calendars/
│   ├── mod.rs
│   ├── business_calendar_binding.rs
│   ├── holiday_calendar_binding.rs
│   ├── business_day_adjustment.rs
│   ├── timezone_binding.rs
│   └── due_date_resolution.rs
│
├── discounts/
│   ├── mod.rs
│   ├── early_payment_discount.rs
│   ├── settlement_discount.rs
│   ├── discount_window.rs
│   ├── discount_eligibility.rs
│   └── discount_entitlement.rs
│
└── amendments/
    ├── mod.rs
    ├── terms_amendment.rs
    ├── due_date_extension.rs
    ├── payment_deferral.rs
    ├── creditor_consent_binding.rs
    └── amendment_history.rs
```

Payment terms must support arbitrary contractual schedules, rather than a fixed list of seven-, thirty- or sixty-day periods.

### PART XIV — INSTALMENTS AND RECURRING OBLIGATIONS

### 26\. Instalment management

```text
src/instalments/
├── mod.rs
├── instalment_plan.rs
├── instalment_reference.rs
├── instalment_schedule.rs
├── instalment_amount.rs
├── instalment_due_date.rs
├── instalment_status.rs
├── partial_instalment.rs
├── missed_instalment.rs
├── rescheduled_instalment.rs
├── early_settlement_binding.rs
└── instalment_reconciliation.rs
```

### 27\. Recurring payables

```text
src/recurring/
├── mod.rs
├── recurring_obligation.rs
├── recurrence_rule.rs
├── recurrence_version.rs
├── recurring_bill_reference.rs
├── occurrence_identity.rs
├── occurrence_generation.rs
├── variable_amount_binding.rs
├── scheduled_obligation.rs
├── missed_occurrence.rs
├── recurrence_suspension.rs
├── recurrence_termination.rs
├── scheduler_binding.rs
└── recurrence_reconciliation.rs
```

Runtime shall own scheduling execution.

Payables shall own the contractual recurrence rules and the identity of each generated obligation.

Recurring estimates must not automatically become recognised liabilities before the relevant recognition conditions are met.

### PART XV — ACCRUALS AND UNBILLED OBLIGATIONS

### 28\. Accrued payable integration

```text
src/accruals/
├── mod.rs
├── accrual_reference.rs
├── accrual_context.rs
├── accrued_obligation.rs
│
├── sources/
│   ├── mod.rs
│   ├── goods_received_not_invoiced.rs
│   ├── services_received_not_invoiced.rs
│   ├── utility_accrual.rs
│   ├── contractual_accrual.rs
│   └── milestone_accrual.rs
│
├── estimation/
│   ├── mod.rs
│   ├── estimated_amount_binding.rs
│   ├── estimation_evidence.rs
│   ├── uncertainty_classification.rs
│   └── estimation_revision.rs
│
└── reconciliation/
    ├── mod.rs
    ├── accounting_recognition_binding.rs
    ├── invoice_arrival.rs
    ├── accrual_application.rs
    ├── accrual_reversal_binding.rs
    ├── residual_accrual.rs
    └── accrual_reconciliation.rs
```

Accounting remains responsible for recognition and measurement of accrued liabilities.

Payables tracks the obligation's operational relationship to invoices, suppliers and settlements.

### PART XVI — ADVANCES AND PREPAYMENTS

### 29\. Supplier advances

```text
src/prepayments/
├── mod.rs
├── prepayment_registry.rs
├── prepayment_reference.rs
├── supplier_advance.rs
├── deposit_reference.rs
├── advance_request.rs
├── advance_approval_binding.rs
├── settlement_evidence.rs
├── accounting_classification_binding.rs
├── unapplied_advance.rs
├── advance_application.rs
├── partial_application.rs
├── advance_refund_binding.rs
├── advance_recovery.rs
├── advance_impairment_binding.rs
└── prepayment_reconciliation.rs
```

Supplier advances must not be treated automatically as negative expenses or negative liabilities.

Accounting determines their classification and carrying amount.

### PART XVII — ADJUSTMENTS AND CREDIT NOTES

### 30\. Payable adjustments

```text
src/adjustments/
├── mod.rs
├── adjustment_reference.rs
├── adjustment_reason.rs
├── adjustment_status.rs
│
├── notes/
│   ├── mod.rs
│   ├── supplier_credit_note_binding.rs
│   ├── purchaser_debit_note_binding.rs
│   ├── credit_note_application.rs
│   ├── partial_credit_application.rs
│   └── unapplied_credit.rs
│
├── corrections/
│   ├── mod.rs
│   ├── invoice_correction.rs
│   ├── price_correction.rs
│   ├── quantity_correction.rs
│   ├── tax_correction_binding.rs
│   ├── duplicate_invoice_correction.rs
│   └── classification_correction.rs
│
├── returns/
│   ├── mod.rs
│   ├── purchase_return_binding.rs
│   ├── goods_return_evidence.rs
│   ├── service_cancellation_binding.rs
│   └── return_credit_entitlement.rs
│
└── execution/
    ├── mod.rs
    ├── adjustment_request.rs
    ├── adjustment_approval.rs
    ├── accounting_binding.rs
    ├── reversal_binding.rs
    └── adjustment_reconciliation.rs
```

Committed financial history shall not be edited to conceal an adjustment.

Corrections must use authorised financial correction or reversal mechanisms.

### PART XVIII — PAYMENT ALLOCATION

### 31\. Allocation subsystem

```text
src/allocations/
├── mod.rs
├── allocation_registry.rs
├── allocation_reference.rs
├── allocation_context.rs
├── allocation_status.rs
│
├── methods/
│   ├── mod.rs
│   ├── explicit_allocation.rs
│   ├── oldest_due_first.rs
│   ├── oldest_invoice_first.rs
│   ├── proportional_allocation.rs
│   ├── priority_allocation.rs
│   ├── contractual_allocation.rs
│   └── custom_allocation.rs
│
├── types/
│   ├── mod.rs
│   ├── payment_allocation.rs
│   ├── credit_allocation.rs
│   ├── advance_allocation.rs
│   ├── discount_allocation.rs
│   ├── withholding_allocation.rs
│   ├── partial_allocation.rs
│   └── multi_invoice_allocation.rs
│
├── validation/
│   ├── mod.rs
│   ├── available_amount_guard.rs
│   ├── outstanding_amount_guard.rs
│   ├── currency_validation.rs
│   ├── creditor_scope_validation.rs
│   ├── duplicate_allocation_guard.rs
│   └── residual_validation.rs
│
└── lifecycle/
    ├── mod.rs
    ├── allocation_preview.rs
    ├── allocation_confirmation.rs
    ├── allocation_reversal.rs
    ├── reallocation.rs
    ├── unapplied_balance.rs
    └── allocation_reconciliation.rs
```

### 32\. Allocation illustration

### Supplier payment allocation

Invoice A

Invoice B

Invoice C

Confirmed payment amount (USD)

Oldest firstProportional

Invoice A

$1,000.00

Allocated: $1,000.00Outstanding: $0.00

Invoice B

$1,500.00

Allocated: $800.00Outstanding: $700.00

Invoice C

$2,000.00

Allocated: $0.00Outstanding: $2,000.00

Total outstanding

### $2,700.00

Unapplied payment

### $0.00

Illustrative USD calculation. Production allocation shall use Vimbai's authoritative exact monetary arithmetic and applicable creditor instructions.

FIFO shall remain available as a policy, but shall no longer be the only implicit allocation mechanism.

### PART XIX — SETTLEMENT MANAGEMENT

### 33\. Settlement subsystem

```text
src/settlements/
├── mod.rs
├── settlement_registry.rs
├── settlement_reference.rs
├── settlement_context.rs
├── settlement_status.rs
│
├── requests/
│   ├── mod.rs
│   ├── settlement_request.rs
│   ├── settlement_proposal.rs
│   ├── settlement_eligibility.rs
│   ├── settlement_reservation.rs
│   ├── settlement_approval_binding.rs
│   └── settlement_cancellation.rs
│
├── methods/
│   ├── mod.rs
│   ├── cash_settlement_binding.rs
│   ├── bank_settlement_binding.rs
│   ├── mobile_money_binding.rs
│   ├── cheque_settlement_binding.rs
│   ├── non_cash_settlement_binding.rs
│   ├── offset_settlement_binding.rs
│   └── custom_settlement_binding.rs
│
├── confirmation/
│   ├── mod.rs
│   ├── settlement_evidence.rs
│   ├── settlement_confirmation.rs
│   ├── partial_settlement.rs
│   ├── failed_settlement.rs
│   ├── returned_payment.rs
│   ├── settlement_reversal.rs
│   └── uncertain_settlement.rs
│
└── reconciliation/
    ├── mod.rs
    ├── settlement_allocation.rs
    ├── accounting_receipt_binding.rs
    ├── treasury_evidence_binding.rs
    ├── duplicate_settlement_guard.rs
    ├── outstanding_settlement.rs
    └── settlement_reconciliation.rs
```

### 33.1 No direct money transfers

Vimbai Payables shall not independently:

* Hold user money.

* Operate bank accounts.

* Custody payment instruments.

* Execute bank transfers.

* Operate a payment gateway.

* Represent a proposed payment as a completed transfer.

It shall manage obligations, payment proposals, external settlement evidence and financial reconciliation.

### PART XX — PAYMENT PLANNING

### 34\. Payment planning subsystem

The existing `due_plan()` and `due_plan_of_book()` functions shall evolve into this subsystem.

```text
src/payment_planning/
├── mod.rs
├── planning_context.rs
├── payment_plan.rs
├── planning_policy.rs
├── planning_snapshot.rs
│
├── priorities/
│   ├── mod.rs
│   ├── due_date_priority.rs
│   ├── overdue_priority.rs
│   ├── critical_supplier_priority.rs
│   ├── contractual_priority.rs
│   ├── discount_priority.rs
│   ├── statutory_priority_binding.rs
│   └── custom_priority.rs
│
├── constraints/
│   ├── mod.rs
│   ├── liquidity_binding.rs
│   ├── budget_binding.rs
│   ├── payment_hold.rs
│   ├── disputed_obligation_guard.rs
│   ├── currency_constraint.rs
│   └── approval_constraint.rs
│
├── proposals/
│   ├── mod.rs
│   ├── individual_payment.rs
│   ├── creditor_payment_group.rs
│   ├── batch_payment_proposal.rs
│   ├── partial_payment_proposal.rs
│   ├── scheduled_payment_proposal.rs
│   └── deferred_payment_proposal.rs
│
└── evaluation/
    ├── mod.rs
    ├── funding_gap.rs
    ├── overdue_exposure.rs
    ├── discount_opportunity.rs
    ├── payment_plan_preview.rs
    ├── payment_plan_approval.rs
    └── payment_plan_reconciliation.rs
```

### 35\. Payment planning illustration

Illustrative recognised payables

### $125,000

Overdue

$25,000

Due within 7 days

$35,000

Due within 8–30 days

$45,000

Due later

$20,000

Available settlement funding

### $45,000

Funding gap for overdue and near-term obligations

### $15,000

Illustrative data, not actual Vimbai financial records.

Treasury shall determine available liquidity. Payables shall determine outstanding obligations and eligible payment priorities.

### PART XXI — AGEING ANALYSIS

### 36\. Ageing subsystem

```text
src/ageing/
├── mod.rs
├── ageing_context.rs
├── ageing_snapshot.rs
├── ageing_policy.rs
├── ageing_bucket.rs
├── bucket_configuration.rs
├── ageing_basis.rs
├── due_date_ageing.rs
├── invoice_date_ageing.rs
├── overdue_classification.rs
├── undated_obligations.rs
├── disputed_obligations.rs
├── creditor_ageing.rs
├── consolidated_ageing.rs
├── historical_ageing.rs
└── ageing_reconciliation.rs
```

### Illustrative accounts payable ageing

Outstanding obligations by days overdue

Total overdue

$25,000

Percentage overdue

20%

Ageing buckets shall be configurable.

An obligation without a valid due date must be reported separately rather than silently classified as current or overdue.

### PART XXII — DISCOUNTS AND PENALTIES

### 37\. Discount management

```text
src/discounts/
├── mod.rs
├── discount_reference.rs
├── discount_terms_binding.rs
├── early_payment_eligibility.rs
├── settlement_discount.rs
├── volume_rebate_binding.rs
├── conditional_discount.rs
├── discount_expiry.rs
├── discount_application.rs
├── accounting_binding.rs
└── discount_reconciliation.rs
```

### 38\. Late-payment obligations

```text
src/penalties/
├── mod.rs
├── penalty_reference.rs
├── penalty_policy_binding.rs
├── late_payment_interest_binding.rs
├── contractual_charge.rs
├── grace_period.rs
├── penalty_eligibility.rs
├── penalty_dispute.rs
├── penalty_waiver.rs
├── accounting_binding.rs
└── penalty_reconciliation.rs
```

General interest calculation engines shall not be duplicated.

Payables owns the applicability of contractual charges and discounts to payable obligations.

### PART XXIII — RETENTIONS AND CONTRACTUAL HOLDBACKS

### 39\. Retention subsystem

```text
src/retentions/
├── mod.rs
├── retention_registry.rs
├── retention_reference.rs
├── retention_agreement.rs
├── retention_amount_binding.rs
├── retention_percentage.rs
├── retention_period.rs
├── release_conditions.rs
├── milestone_evidence.rs
├── defects_period_binding.rs
├── partial_release.rs
├── retention_release.rs
├── retention_dispute.rs
├── settlement_binding.rs
└── retention_reconciliation.rs
```

This subsystem shall support construction, engineering, professional services and other contracts involving retained amounts.

A retained amount must not disappear from the financial position merely because it is not yet eligible for payment.

### PART XXIV — DISPUTES AND PAYMENT HOLDS

### 40\. Dispute management

```text
src/disputes/
├── mod.rs
├── dispute_registry.rs
├── dispute_reference.rs
├── dispute_reason.rs
├── dispute_status.rs
├── disputed_obligation.rs
├── disputed_amount.rs
├── undisputed_amount.rs
├── supporting_evidence.rs
├── creditor_communication_binding.rs
├── dispute_negotiation.rs
├── resolution_agreement.rs
├── credit_note_binding.rs
├── adjustment_binding.rs
├── settlement_binding.rs
└── dispute_closure.rs
```

### 41\. Payment holds

```text
src/holds/
├── mod.rs
├── hold_reference.rs
├── hold_reason.rs
├── hold_scope.rs
├── compliance_hold.rs
├── security_hold.rs
├── dispute_hold.rs
├── documentation_hold.rs
├── contractual_hold.rs
├── duplicate_invoice_hold.rs
├── hold_approval_binding.rs
├── hold_release.rs
└── hold_history.rs
```

A payment hold prevents an applicable settlement operation. It does not automatically remove a recognised liability.

### PART XXV — REFUNDS AND OVERPAYMENTS

### 42\. Recoverable supplier amounts

```text
src/recoveries/
├── mod.rs
├── recovery_reference.rs
├── recovery_entitlement.rs
├── overpayment_detection.rs
├── duplicate_payment_detection.rs
├── supplier_refund_request.rs
├── refund_entitlement.rs
├── refund_confirmation.rs
├── unapplied_supplier_credit.rs
├── advance_recovery_binding.rs
├── receivable_reclassification_binding.rs
├── offset_binding.rs
└── recovery_reconciliation.rs
```

Where an overpayment becomes an independently recognised receivable, Accounting and Receivables shall own the appropriate financial representation.

Payables shall retain the source relationship and recovery evidence.

### PART XXVI — NETTING AND INTERCOMPANY PAYABLES

### 43\. Netting

```text
src/netting/
├── mod.rs
├── netting_request.rs
├── netting_agreement.rs
├── payable_position_binding.rs
├── receivable_position_binding.rs
├── legal_offset_right_binding.rs
├── settlement_intention_binding.rs
├── netting_eligibility.rs
├── bilateral_netting.rs
├── multilateral_netting_binding.rs
├── netting_approval.rs
├── accounting_binding.rs
└── netting_reconciliation.rs
```

### 44\. Intercompany obligations

```text
src/intercompany/
├── mod.rs
├── related_entity_reference.rs
├── intercompany_obligation.rs
├── counterparty_balance_binding.rs
├── reciprocal_transaction_reference.rs
├── intercompany_confirmation.rs
├── intercompany_discrepancy.rs
├── cross_entity_settlement_binding.rs
├── transfer_pricing_binding.rs
├── consolidation_binding.rs
└── intercompany_reconciliation.rs
```

Payables must not independently eliminate intercompany balances from consolidated financial statements.

Consolidation and accounting offset requirements remain with their authoritative components.

### PART XXVII — MULTI-CURRENCY PAYABLES

### 45\. Foreign currency obligations

```text
src/currency/
├── mod.rs
├── transaction_currency.rs
├── functional_currency_binding.rs
├── settlement_currency.rs
├── exchange_rate_binding.rs
├── exchange_rate_evidence.rs
├── foreign_currency_obligation.rs
├── foreign_currency_open_item.rs
├── carrying_amount_binding.rs
├── remeasurement_binding.rs
├── realised_difference_binding.rs
├── unrealised_difference_binding.rs
├── cross_currency_allocation.rs
└── currency_reconciliation.rs
```

The crate must distinguish:

| Currency concept      | Meaning                                       |
| --------------------- | --------------------------------------------- |
| Transaction currency  | Currency in which the obligation arose        |
| Functional currency   | Authoritative accounting measurement currency |
| Settlement currency   | Currency used to discharge the obligation     |
| Presentation currency | Currency used in applicable reports           |

Accounting shall own foreign currency recognition and remeasurement.

Payables shall retain the obligation's original currency, settlement relationships and applicable exchange-rate evidence.

### PART XXVIII — TAXATION

### 46\. Tax integration

```text
src/taxation/
├── mod.rs
├── payable_tax_context.rs
├── supplier_tax_reference.rs
├── invoice_tax_binding.rs
├── input_tax_binding.rs
├── recoverable_tax_binding.rs
├── non_recoverable_tax_binding.rs
├── withholding_tax_binding.rs
├── reverse_charge_binding.rs
├── import_tax_binding.rs
├── tax_exemption_binding.rs
├── tax_adjustment_binding.rs
├── tax_settlement_binding.rs
└── tax_reconciliation.rs
```

Payables shall not maintain an independent tax calculation engine or hardcode statutory tax rates.

It shall consume authoritative tax outcomes and associate them with the appropriate payable obligations.

### PART XXIX — BUDGET AND COMMITMENT INTEGRATION

### 47\. Expenditure control

```text
src/expenditure_control/
├── mod.rs
├── expenditure_context.rs
├── budget_reference.rs
├── budget_availability_binding.rs
├── procurement_commitment_binding.rs
├── encumbrance_binding.rs
├── commitment_consumption_binding.rs
├── commitment_release_binding.rs
├── expenditure_authority_binding.rs
├── overspending_signal.rs
├── restricted_fund_binding.rs
├── appropriation_binding.rs
└── expenditure_reconciliation.rs
```

This shall support public-sector expenditure, restricted NPO funds, project expenditure and business budgets.

The system must distinguish:

* Budgeted expenditure.

* Purchase commitments.

* Received goods or services.

* Recognised liabilities.

* Approved payment proposals.

* Completed settlements.

These are different economic and operational states.

### PART XXX — ACCOUNTING INTEGRATION

### 48\. Accounting contracts

```text
src/accounting/
├── mod.rs
├── accounting_context.rs
├── account_purpose_binding.rs
├── creditor_dimension_binding.rs
├── obligation_dimension_binding.rs
├── project_dimension_binding.rs
├── department_dimension_binding.rs
│
├── facts/
│   ├── mod.rs
│   ├── purchase_invoice_fact.rs
│   ├── service_invoice_fact.rs
│   ├── expense_claim_fact.rs
│   ├── accrued_obligation_fact.rs
│   ├── supplier_advance_fact.rs
│   ├── credit_note_fact.rs
│   ├── debit_note_fact.rs
│   ├── purchase_return_fact.rs
│   ├── settlement_fact.rs
│   ├── discount_fact.rs
│   ├── retention_fact.rs
│   ├── refund_fact.rs
│   └── adjustment_fact.rs
│
├── recognition/
│   ├── mod.rs
│   ├── recognition_request.rs
│   ├── recognition_policy_binding.rs
│   ├── journal_draft_binding.rs
│   ├── committed_receipt.rs
│   ├── rejected_receipt.rs
│   ├── uncertain_outcome.rs
│   └── reversal_binding.rs
│
└── reconciliation/
    ├── mod.rs
    ├── liability_reconciliation.rs
    ├── creditor_reconciliation.rs
    ├── control_account_reconciliation.rs
    ├── settlement_reconciliation.rs
    ├── expense_reconciliation.rs
    └── reconciliation_evidence.rs
```

### 49\. End-to-end financial processing

Supplier invoice or obligation entered

Economic event and supporting evidence

Payables validation

Creditor, amount, terms and duplicate checks

Matching and applicable approvals

Purchase, receipt and contractual evidence

Accounting recognition

Applicable accounting principles applied

Ledger Core commit

Financial effects recorded atomically and durably

Open-item projection

Recognised creditor obligation becomes available

Continuous reporting

Updated financial statements and payable reports

Users shall be able to obtain updated creditor balances, financial statements and payable reports at any minute, hour, day or year without waiting for a conventional period close.

Reports must disclose their committed state and projection freshness.

### 50\. Example accounting integration

A supplier invoice of $10,000 is recognised for inventory received.

| Account          | Debit   | Credit  |
| ---------------- | ------- | ------- |
| Inventory        | $10,000 |         |
| Accounts payable |         | $10,000 |

A subsequent confirmed payment of $4,000:

| Account          | Debit  | Credit |
| ---------------- | ------ | ------ |
| Accounts payable | $4,000 |        |
| Bank             |        | $4,000 |

The remaining open item is $6,000.

Payables manages the invoice obligation, outstanding amount and payment allocation. Accounting determines the appropriate entries, and Ledger Core guarantees their financial integrity.

### PART XXXI — RECONCILIATION

### 51\. Reconciliation subsystem

```text
src/reconciliation/
├── mod.rs
├── reconciliation_context.rs
├── reconciliation_request.rs
├── reconciliation_snapshot.rs
├── reconciliation_result.rs
│
├── internal/
│   ├── mod.rs
│   ├── creditor_balance_reconciliation.rs
│   ├── open_item_reconciliation.rs
│   ├── control_account_reconciliation.rs
│   ├── expense_claim_reconciliation.rs
│   ├── allocation_reconciliation.rs
│   └── settlement_reconciliation.rs
│
├── external/
│   ├── mod.rs
│   ├── supplier_statement_binding.rs
│   ├── supplier_confirmation.rs
│   ├── external_payment_binding.rs
│   ├── intercompany_confirmation.rs
│   └── external_discrepancy.rs
│
├── discrepancies/
│   ├── mod.rs
│   ├── missing_invoice.rs
│   ├── missing_credit_note.rs
│   ├── missing_payment.rs
│   ├── duplicate_transaction.rs
│   ├── allocation_difference.rs
│   ├── currency_difference.rs
│   ├── timing_difference.rs
│   └── unexplained_difference.rs
│
└── resolution/
    ├── mod.rs
    ├── discrepancy_investigation.rs
    ├── correction_request.rs
    ├── tolerance_policy_binding.rs
    ├── authorised_resolution.rs
    ├── reconciliation_approval.rs
    └── reconciliation_evidence.rs
```

### 52\. Reconciliation requirements

The following must reconcile for the same accounting scope, currency basis and committed snapshot:

\\text{Creditor subledger position}
=
\\text{Payables control account position}

The reconciliation result must distinguish:

| Result                      | Meaning                                                      |
| --------------------------- | ------------------------------------------------------------ |
| Exact match                 | No difference                                                |
| Within authorised tolerance | Difference exists but satisfies an applicable policy         |
| Unreconciled                | Unresolved difference                                        |
| Incomplete evidence         | Required information unavailable                             |
| Stale projection            | Compared information is not from equivalent committed states |

The existing sub-cent tolerance must not conceal genuine discrepancies.

### PART XXXII — MONETARY CORRECTNESS

### 53\. Payables-specific arithmetic

```text
src/figures/
├── mod.rs
├── obligation_total.rs
├── outstanding_amount.rs
├── allocation_total.rs
├── unapplied_amount.rs
├── instalment_total.rs
├── discount_entitlement.rs
├── retention_amount.rs
├── settlement_total.rs
├── ageing_total.rs
├── creditor_total.rs
├── currency_total_binding.rs
├── residual_allocation.rs
└── monetary_reconciliation.rs
```

### Mandatory monetary rules

* Use `vimbai_common::Money`.

* Preserve Vimbai's six-decimal monetary wire-boundary policy.

* Use authoritative exact arithmetic internally.

* Never use binary floating point for authoritative financial calculations.

* Never silently replace invalid financial amounts with zero.

* Never combine incompatible currencies without authorised conversion.

* Preserve deterministic rounding and residual allocation.

* Reject unexplained over-allocation.

* Support monetary amounts without arbitrary business-scale limits.

* Reconcile every allocation against its original obligation and settlement evidence.

The crate must not introduce another Money implementation.

### PART XXXIII — APPROVALS AND GOVERNANCE

### 54\. Approval integration

```text
src/approvals/
├── mod.rs
├── approval_context.rs
├── approval_request.rs
├── approval_requirement.rs
├── obligation_approval_binding.rs
├── invoice_approval_binding.rs
├── expense_approval_binding.rs
├── exception_approval_binding.rs
├── settlement_approval_binding.rs
├── batch_approval_binding.rs
├── adjustment_approval_binding.rs
├── delegated_approval_binding.rs
├── approval_expiry.rs
├── approval_revocation.rs
└── approval_evidence.rs
```

### 55\. Segregation of duties

The system must support configurable separation between:

| Role                | Responsibility                                      |
| ------------------- | --------------------------------------------------- |
| Requester           | Submits obligation or expense                       |
| Purchaser           | Initiates authorised procurement                    |
| Receiver            | Confirms goods or services received                 |
| Reviewer            | Validates invoice and supporting evidence           |
| Approver            | Authorises applicable expenditure                   |
| Accountant          | Performs financial recognition                      |
| Settlement operator | Records or initiates authorised external settlement |
| Reconciler          | Reconciles financial outcomes                       |
| Auditor             | Independently verifies evidence                     |

A small business may assign several responsibilities to one person under an authorised policy. Larger organisations may require strict independent approval.

Security remains the authoritative enforcement component.

### PART XXXIV — DOCUMENTS AND MULTIMODAL INTEGRATION

### 56\. Payable documents

```text
src/documents/
├── mod.rs
├── supplier_invoice_binding.rs
├── purchase_order_binding.rs
├── goods_receipt_binding.rs
├── delivery_note_binding.rs
├── expense_receipt_binding.rs
├── debit_note_binding.rs
├── credit_note_binding.rs
├── supplier_statement_binding.rs
├── payment_voucher_binding.rs
├── remittance_advice_binding.rs
├── reimbursement_voucher_binding.rs
├── settlement_confirmation_binding.rs
├── retention_certificate_binding.rs
├── dispute_document_binding.rs
└── document_verification_binding.rs
```

### 57\. OCR and multimodal integration

```text
src/extraction/
├── mod.rs
├── extraction_request_binding.rs
├── extracted_invoice_binding.rs
├── extracted_receipt_binding.rs
├── extracted_statement_binding.rs
├── extracted_credit_note_binding.rs
├── extraction_confidence_binding.rs
├── field_mapping.rs
├── extraction_validation.rs
├── human_review_binding.rs
└── extraction_provenance.rs
```

A user shall be able to photograph a supplier invoice, receipt or physical purchases ledger and obtain a structured draft.

Extracted information must be validated before it becomes an authoritative financial obligation.

OCR and multimodal processing itself remains outside Payables.

### PART XXXV — SECURITY AND PRIVACY

### 58\. Security integration

```text
src/security/
├── mod.rs
├── actor_context_binding.rs
├── organisation_scope_binding.rs
├── book_scope_binding.rs
├── creditor_access_binding.rs
├── invoice_access_binding.rs
├── expense_access_binding.rs
├── settlement_access_binding.rs
├── approval_authority_binding.rs
├── segregation_of_duties.rs
├── sensitive_data_guard.rs
├── supplier_details_change_guard.rs
├── export_authorisation.rs
├── delegated_authority_binding.rs
└── security_evidence.rs
```

### 59\. Fraud evidence

```text
src/fraud_evidence/
├── mod.rs
├── duplicate_invoice_signal.rs
├── duplicate_payment_signal.rs
├── duplicate_receipt_signal.rs
├── inflated_invoice_signal.rs
├── invoice_splitting_signal.rs
├── fictitious_supplier_signal.rs
├── changed_settlement_details_signal.rs
├── unauthorised_expense_signal.rs
├── excessive_reimbursement_signal.rs
├── conflicting_approval_signal.rs
├── unusual_credit_note_signal.rs
├── unauthorised_refund_signal.rs
├── related_party_signal.rs
├── risk_escalation_binding.rs
└── incident_binding.rs
```

Payables shall produce explainable domain-specific fraud indicators.

Risk and Security shall determine authoritative risk responses. A signal must not automatically be treated as proof of fraud.

### PART XXXVI — OFFLINE-FIRST OPERATIONS

### 60\. Offline subsystem

```text
src/offline/
├── mod.rs
├── offline_context.rs
├── local_invoice_draft.rs
├── local_expense_claim.rs
├── local_obligation_record.rs
├── local_receipt_evidence.rs
├── local_settlement_evidence.rs
├── cached_creditor_terms.rs
├── cached_policy_binding.rs
├── cached_authority_binding.rs
├── provisional_allocation.rs
├── provisional_obligation.rs
├── deferred_accounting_binding.rs
├── synchronisation_binding.rs
└── offline_reconciliation.rs
```

| Operation                                | Offline capability                            |
| ---------------------------------------- | --------------------------------------------- |
| Record supplier invoice                  | Supported                                     |
| Capture receipt evidence                 | Supported                                     |
| Submit expense locally                   | Supported                                     |
| View locally committed creditor balances | Supported                                     |
| Calculate due dates                      | Supported                                     |
| Generate payment proposals               | Supported                                     |
| Record external payment evidence         | Supported                                     |
| Finalise accounting recognition          | Within valid local authority                  |
| Approve shared obligations               | Subject to valid delegated authority          |
| Confirm shared settlement                | Requires sufficient authoritative evidence    |
| Synchronise records                      | When permitted connectivity becomes available |

A self-contained offline Book shall be able to complete authorised local financial operations without depending on Vimbai's central infrastructure.

Shared distributed Books require stronger authority and conflict controls.

### PART XXXVII — DISTRIBUTED OPERATIONS

### 61\. Distributed payable contracts

```text
src/distributed/
├── mod.rs
├── distributed_context.rs
├── obligation_authority_scope.rs
├── creditor_authority_binding.rs
├── shared_obligation_reference.rs
├── distributed_invoice_identity.rs
├── settlement_reservation_binding.rs
├── allocation_authority.rs
├── delegated_operation.rs
├── authority_epoch_binding.rs
├── partition_context.rs
├── conflicting_obligation.rs
├── conflicting_settlement.rs
├── duplicate_operation_detection.rs
├── cross_entity_reconciliation.rs
└── federation_binding.rs
```

Independent organisations and authorised shared Books

Mobile

Desktop

Self-hosted

Cloud

Each deployment operates within its own authorised scope. Distributed infrastructure remains the responsibility of Runtime, Storage and Synchronisation.

Payables shall not implement distributed consensus, network transport or database replication.

### PART XXXVIII — CONCURRENCY

### 62\. Domain concurrency invariants

```text
src/concurrency/
├── mod.rs
├── operation_identity.rs
├── expected_version.rs
├── duplicate_invoice_guard.rs
├── obligation_version_guard.rs
├── expense_approval_guard.rs
├── open_item_guard.rs
├── allocation_capacity_guard.rs
├── settlement_reservation_guard.rs
├── advance_application_guard.rs
├── credit_application_guard.rs
├── recurring_occurrence_guard.rs
├── payment_hold_guard.rs
├── batch_operation_guard.rs
├── conflict_classification.rs
└── reconciliation_binding.rs
```

### 63\. Concurrent settlement example

Original outstanding invoice

### $10,000

Concurrent request A

### $7,000

Concurrent request B

### $6,000

Allocation capacity guard

Requested total: $13,000

Request A accepted

$7,000

Request B conflicts

Only $3,000 remains available

Illustrative ordering. Either request could win depending on the authoritative commit order. Both must not be accepted against the same outstanding amount.

Database adapters shall provide atomic state transitions and appropriate isolation.

Runtime shall manage concurrent execution.

Payables shall define and enforce the domain invariants.

### PART XXXIX — RESILIENCE AND RECOVERY

### 64\. Recovery subsystem

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── interrupted_invoice_intake.rs
├── interrupted_obligation_creation.rs
├── interrupted_expense_approval.rs
├── interrupted_matching.rs
├── interrupted_recognition.rs
├── interrupted_allocation.rs
├── interrupted_settlement.rs
├── interrupted_batch_operation.rs
├── interrupted_recurring_occurrence.rs
├── uncertain_accounting_outcome.rs
├── uncertain_settlement_outcome.rs
├── projection_recovery_binding.rs
├── duplicate_operation_detection.rs
├── reconciliation_plan.rs
├── recovery_verification.rs
└── recovery_evidence.rs
```

### 65\. Required failure behaviour

| Failure                         | Required behaviour                           |
| ------------------------------- | -------------------------------------------- |
| Power loss during invoice entry | Recover durable draft or committed operation |
| Accounting timeout              | Preserve uncertain outcome and reconcile     |
| Duplicate invoice submission    | Prevent duplicate obligation                 |
| Repeated expense approval       | No duplicate recognition                     |
| Network loss during settlement  | Do not falsely confirm payment               |
| Database failure                | No false success response                    |
| Concurrent allocation conflict  | Prevent over-allocation                      |
| Projection corruption           | Rebuild from authoritative records           |
| Invalid historical amount       | Reject or quarantine affected data           |
| Failed software upgrade         | Preserve existing financial evidence         |
| Interrupted payment batch       | Recover individual operation outcomes        |
| Failure in another organisation | Contain the affected failure domain          |

Financial operations requiring atomicity must use an appropriate shared transaction boundary.

Where cross-component atomicity is unavailable, durable workflow state, idempotent requests and reconciliation shall prevent false completion and duplicate financial effects.

### PART XL — REPORTING

### 66\. Payables reporting

```text
src/reporting/
├── mod.rs
├── reporting_context.rs
├── reporting_snapshot.rs
├── reporting_period.rs
│
├── creditors/
│   ├── mod.rs
│   ├── creditor_register.rs
│   ├── creditor_statement.rs
│   ├── creditor_balance_report.rs
│   ├── creditor_transaction_history.rs
│   └── creditor_concentration.rs
│
├── obligations/
│   ├── mod.rs
│   ├── outstanding_obligations.rs
│   ├── open_item_report.rs
│   ├── overdue_obligations.rs
│   ├── accrued_obligations.rs
│   ├── disputed_obligations.rs
│   └── recurring_obligations.rs
│
├── expenses/
│   ├── mod.rs
│   ├── expense_claim_register.rs
│   ├── expense_category_report.rs
│   ├── employee_expense_report.rs
│   ├── approval_status_report.rs
│   └── reimbursement_report.rs
│
├── settlements/
│   ├── mod.rs
│   ├── payment_history.rs
│   ├── payment_schedule.rs
│   ├── allocation_report.rs
│   ├── unapplied_payment_report.rs
│   ├── discount_report.rs
│   └── refund_report.rs
│
├── controls/
│   ├── mod.rs
│   ├── purchases_control_account.rs
│   ├── reconciliation_report.rs
│   ├── matching_exception_report.rs
│   ├── payment_hold_report.rs
│   └── discrepancy_report.rs
│
└── freshness/
    ├── mod.rs
    ├── committed_version.rs
    ├── projection_progress.rs
    ├── consistency_status.rs
    └── report_provenance.rs
```

### 67\. Continuous financial dashboard

### Vimbai Payables — illustrative dashboard

Total outstanding

### $125,000

Overdue

### $25,000

Due within 7 days

### $35,000

Disputed amount

### $8,500

Supplier advances

### $12,000

Pending expense claims

### $4,250

### Monthly outstanding payable position

Demonstration data. Actual financial dashboards shall use committed accounting evidence and reconciled projections.

The UI shall expose different levels of complexity according to the user's Book and responsibilities.

A personal user should not be overwhelmed by enterprise procurement controls.

### PART XLI — DOMAIN ANALYTICS AND INTELLIGENCE

### 68\. Payable-specific analytics

```text
src/analytics/
├── mod.rs
├── creditor_concentration.rs
├── overdue_exposure.rs
├── payment_behaviour.rs
├── settlement_duration.rs
├── discount_utilisation.rs
├── invoice_processing_duration.rs
├── matching_exception_frequency.rs
├── expense_processing_duration.rs
├── dispute_duration.rs
├── days_payable_outstanding_binding.rs
├── cash_requirement_binding.rs
├── historical_comparison.rs
└── analytics_evidence.rs
```

### 69\. Intelligence signals

```text
src/signals/
├── mod.rs
├── upcoming_payment_signal.rs
├── overdue_payment_signal.rs
├── funding_gap_signal.rs
├── discount_expiry_signal.rs
├── duplicate_invoice_signal.rs
├── unmatched_invoice_signal.rs
├── unclaimed_credit_signal.rs
├── outstanding_advance_signal.rs
├── excessive_expense_signal.rs
├── unresolved_dispute_signal.rs
├── supplier_concentration_signal.rs
├── recurring_bill_change_signal.rs
└── intelligence_binding.rs
```

Vimbai Intelligence may consume these signals to identify actionable problems.

General forecasting, machine learning and intelligence execution must not be duplicated within Payables.

### PART XLII — COMPLIANCE AND AUDIT

### 70\. Compliance integration

```text
src/compliance/
├── mod.rs
├── supplier_eligibility_binding.rs
├── procurement_compliance_binding.rs
├── invoice_requirement_binding.rs
├── tax_requirement_binding.rs
├── expenditure_authority_binding.rs
├── public_sector_requirement_binding.rs
├── restricted_fund_binding.rs
├── sanctions_screening_binding.rs
├── cross_border_requirement_binding.rs
├── record_retention_binding.rs
└── compliance_evidence.rs
```

### 71\. Audit integration

```text
src/audit/
├── mod.rs
├── obligation_evidence.rs
├── invoice_evidence.rs
├── matching_evidence.rs
├── expense_claim_evidence.rs
├── approval_evidence.rs
├── recognition_evidence.rs
├── allocation_evidence.rs
├── settlement_evidence.rs
├── adjustment_evidence.rs
├── dispute_evidence.rs
├── reconciliation_evidence.rs
├── historical_provenance.rs
└── audit_binding.rs
```

The Payables crate shall expose independently verifiable evidence.

It must not become a separate audit or regulatory compliance engine.

### PART XLIII — POLICIES AND CONFIGURATION

### 72\. Policy subsystem

```text
src/policies/
├── mod.rs
├── payable_policy.rs
├── policy_registry.rs
├── policy_version.rs
├── policy_resolution.rs
├── policy_validation.rs
│
├── obligations/
│   ├── mod.rs
│   ├── recognition_binding.rs
│   ├── obligation_validation.rs
│   ├── duplicate_detection.rs
│   └── amendment_policy.rs
│
├── matching/
│   ├── mod.rs
│   ├── matching_requirement.rs
│   ├── quantity_tolerance.rs
│   ├── price_tolerance.rs
│   └── exception_policy.rs
│
├── expenses/
│   ├── mod.rs
│   ├── category_policy.rs
│   ├── eligibility_policy.rs
│   ├── reimbursement_policy.rs
│   └── evidence_requirement.rs
│
├── settlements/
│   ├── mod.rs
│   ├── allocation_policy.rs
│   ├── payment_priority.rs
│   ├── discount_policy.rs
│   ├── settlement_policy.rs
│   └── payment_hold_policy.rs
│
└── reporting/
    ├── mod.rs
    ├── ageing_policy.rs
    ├── reconciliation_policy.rs
    ├── reporting_scope.rs
    └── freshness_requirement.rs
```

The following must not be arbitrarily hardcoded:

| Configurable characteristic | Requirement                           |
| --------------------------- | ------------------------------------- |
| Number of creditors         | Resource-aware scalability            |
| Number of invoices          | No fixed business limit               |
| Invoice amount              | Authoritative monetary representation |
| Expense categories          | Extensible classification             |
| Expense limits              | Applicable organisational policy      |
| Payment terms               | Configurable contractual rules        |
| Approval thresholds         | Authorised policy                     |
| Matching tolerances         | Versioned and configurable            |
| Ageing periods              | Configurable                          |
| Payment methods             | Extensible integrations               |
| Reporting periods           | Arbitrary authorised ranges           |
| Query page sizes            | Deployment-specific resource policy   |
| Supported jurisdictions     | Extensible jurisdictional bindings    |

No arbitrary hardcoded business limits does not mean unlimited memory allocation, unbounded queues or unrestricted requests.

### PART XLIV — BOOK-SPECIFIC PROFILES

### 73\. Profile configuration

```text
payables/profiles/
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
├── npo/
│   └── default.json
├── government/
│   └── default.json
├── enterprise/
│   └── default.json
└── custom/
```

### 74\. Different user experiences

Personal

Bills, debts, upcoming payments, recurring obligations and payment history.

Household

Shared bills, rent, utilities, household contributions and outstanding obligations.

Business

Supplier invoices, purchases ledger, expenses, creditor statements and payment planning.

Enterprise

Purchase matching, approval hierarchies, multi-currency obligations, intercompany reconciliation and distributed operations.

Government

Expenditure commitments, appropriation controls, supplier obligations, contract retentions and public-sector accountability.

These profiles configure one domain implementation. They must not introduce separate financial engines.

### PART XLV — EVENTS AND QUERIES

### 75\. Domain events

```text
src/events/
├── mod.rs
├── payable_event.rs
├── creditor_registered.rs
├── invoice_received.rs
├── invoice_validated.rs
├── invoice_matched.rs
├── matching_exception_detected.rs
├── obligation_created.rs
├── obligation_recognised.rs
├── expense_submitted.rs
├── expense_approved.rs
├── expense_rejected.rs
├── reimbursement_recognised.rs
├── payment_proposed.rs
├── settlement_confirmed.rs
├── allocation_completed.rs
├── allocation_reversed.rs
├── credit_applied.rs
├── obligation_overdue.rs
├── payment_hold_created.rs
├── payment_hold_released.rs
├── dispute_opened.rs
├── dispute_resolved.rs
├── obligation_settled.rs
├── reconciliation_completed.rs
└── publication_binding.rs
```

The platform Events component shall own event transport and delivery infrastructure.

### 76\. Query subsystem

```text
src/queries/
├── mod.rs
├── creditor_lookup.rs
├── obligation_lookup.rs
├── invoice_lookup.rs
├── open_item_lookup.rs
├── outstanding_obligations.rs
├── overdue_obligations.rs
├── upcoming_obligations.rs
├── expense_claim_lookup.rs
├── expense_summary_query.rs
├── allocation_lookup.rs
├── settlement_lookup.rs
├── disputed_obligations.rs
├── historical_position.rs
├── committed_snapshot.rs
├── pagination_binding.rs
├── streaming_query.rs
└── aggregate_query.rs
```

All financial aggregates must operate over the complete applicable dataset rather than the first page of results.

### PART XLVI — IMPORT, EXPORT AND MIGRATION

### 77\. Import subsystem

```text
src/import/
├── mod.rs
├── import_request.rs
├── source_mapping.rs
├── creditor_mapping.rs
├── opening_balance_mapping.rs
├── invoice_mapping.rs
├── obligation_mapping.rs
├── expense_mapping.rs
├── credit_note_mapping.rs
├── payment_mapping.rs
├── allocation_mapping.rs
├── historical_transaction_mapping.rs
├── document_extraction_binding.rs
├── duplicate_detection.rs
├── import_preview.rs
├── import_validation.rs
└── import_reconciliation.rs
```

### 78\. Export subsystem

```text
src/export/
├── mod.rs
├── export_request.rs
├── export_scope.rs
├── creditor_export.rs
├── obligation_export.rs
├── invoice_export.rs
├── open_item_export.rs
├── expense_export.rs
├── ageing_export.rs
├── settlement_export.rs
├── reconciliation_export.rs
├── regulatory_export_binding.rs
├── redaction_binding.rs
└── export_receipt.rs
```

### 79\. Legacy migration

```text
src/migration/
├── mod.rs
├── legacy_creditor_transaction.rs
├── legacy_creditor_balance.rs
├── legacy_control_account.rs
├── legacy_transaction_type.rs
├── legacy_discount.rs
├── legacy_refund.rs
├── legacy_undated_transaction.rs
├── legacy_due_plan.rs
├── legacy_fifo_allocation.rs
├── legacy_expense_claim.rs
├── legacy_expense_category.rs
├── legacy_expense_status.rs
├── legacy_approval_evidence.rs
├── legacy_reconciliation_tolerance.rs
├── legacy_record_limit.rs
├── ledger_link_reconciliation.rs
├── migration_validation.rs
└── migration_receipt.rs
```

Historical discounts, refunds and unknown transaction types require explicit migration treatment.

The migration must not retroactively reinterpret previously recorded financial effects without evidence and authorised accounting corrections.

### 80\. Existing function migration mapping

| Existing function           | Proposed destination                                     |
| --------------------------- | -------------------------------------------------------- |
| record_transaction()        | obligations/, accounting/facts/ and compatibility façade |
| purchases_control_summary() | purchases_ledger/control/                                |
| list_creditors()            | creditors/ and queries/                                  |
| creditor_account()          | purchases_ledger/accounts/                               |
| purchases_reconcile()       | reconciliation/internal/                                 |
| due_plan()                  | payment_planning/                                        |
| due_plan_of_book()          | payment_planning/ and queries/                           |
| claim_expense()             | expenses/claims/                                         |
| list_expense_claims()       | queries/expense_claim_lookup.rs                          |
| approve_expense()           | expenses/approvals/                                      |
| reject_expense()            | expenses/approvals/claim_rejection.rs                    |
| expense_summary()           | expenses/summaries/                                      |

Existing public exports and route contracts must remain compatible until their consumers have been migrated.

### PART XLVII — SCALABILITY AND RESOURCE MANAGEMENT

### 81\. Workload contracts

```text
src/workloads/
├── mod.rs
├── workload_descriptor.rs
├── bulk_invoice_intake.rs
├── bulk_creditor_import.rs
├── bulk_expense_processing.rs
├── bulk_matching.rs
├── bulk_allocation.rs
├── batch_payment_planning.rs
├── ageing_workload.rs
├── reconciliation_workload.rs
├── historical_reporting_workload.rs
├── projection_rebuild_workload.rs
├── streaming_contract.rs
├── partitioning_contract.rs
├── cancellation_contract.rs
└── resource_requirements.rs
```

### 82\. Deployment scale

Offline personal device

Individual bills and outstanding obligations

Household

Shared recurring bills and expense records

Small business

Supplier invoices, expenses and creditor accounts

Large enterprise

Complex procurement, matching and settlement workflows

Government

Distributed expenditure and public-sector obligations

Global infrastructure

Independent organisations processing billions of financial events

### Performance requirements

The expanded implementation must support:

* Indexed creditor and open-item lookups.

* Incremental financial projections.

* Cursor-based pagination.

* Complete database-backed aggregation.

* Streaming large imports and exports.

* Partitioned independent workloads.

* Bounded memory consumption.

* Backpressure and cancellation.

* Efficient historical snapshots.

* Reconstructible projections.

* Resource-aware execution.

* Failure isolation between organisations.

Performance targets must be established through benchmarks on representative hardware rather than invented throughput guarantees.

### PART XLVIII — MACHINE-READABLE CONTRACTS

### 83\. Contract directory

```text
payables/contracts/
├── creditor.schema.json
├── obligation.schema.json
├── open-item.schema.json
├── payable-document.schema.json
├── invoice-intake.schema.json
├── matching-request.schema.json
├── matching-result.schema.json
├── matching-exception.schema.json
├── expense-claim.schema.json
├── expense-approval.schema.json
├── reimbursement.schema.json
├── employee-advance.schema.json
├── payment-terms.schema.json
├── instalment.schema.json
├── recurring-obligation.schema.json
├── accrual-binding.schema.json
├── supplier-prepayment.schema.json
├── adjustment.schema.json
├── credit-note-binding.schema.json
├── allocation.schema.json
├── settlement-request.schema.json
├── settlement-evidence.schema.json
├── payment-plan.schema.json
├── ageing-snapshot.schema.json
├── discount-entitlement.schema.json
├── retention.schema.json
├── dispute.schema.json
├── payment-hold.schema.json
├── refund-entitlement.schema.json
├── netting-request.schema.json
├── intercompany-obligation.schema.json
├── accounting-fact.schema.json
├── committed-receipt.schema.json
├── reconciliation-result.schema.json
├── operation-outcome.schema.json
└── payable-event.schema.json
```

Each contract must define its scope, monetary representation, validation, versioning, authorisation, provenance and failure semantics.

### PART XLIX — TESTING AND VERIFICATION

### 84\. Test directory

```text
payables/tests/
├── conformance/
├── integration/
├── creditors/
├── obligations/
├── purchases_ledger/
├── open_items/
├── invoice_intake/
├── matching/
├── expenses/
├── employee_advances/
├── travel_expenses/
├── payment_terms/
├── instalments/
├── recurring/
├── accruals/
├── prepayments/
├── adjustments/
├── allocations/
├── settlements/
├── payment_planning/
├── ageing/
├── discounts/
├── penalties/
├── retentions/
├── disputes/
├── holds/
├── recoveries/
├── netting/
├── intercompany/
├── currency/
├── taxation/
├── expenditure_control/
├── accounting/
├── reconciliation/
├── reporting/
├── security/
├── privacy/
├── concurrency/
├── offline/
├── distributed/
├── recovery/
├── fault_injection/
├── property/
├── migration/
├── compatibility/
└── scale/
```

### 85\. Benchmark directory

```text
payables/benches/
├── creditor_lookup.rs
├── invoice_intake.rs
├── duplicate_detection.rs
├── invoice_matching.rs
├── obligation_creation.rs
├── open_item_lookup.rs
├── expense_processing.rs
├── payment_allocation.rs
├── concurrent_allocations.rs
├── ageing_calculation.rs
├── payment_planning.rs
├── creditor_reconciliation.rs
├── control_account_reconciliation.rs
├── historical_reporting.rs
├── bulk_import.rs
└── projection_rebuild.rs
```

### 86\. Mandatory production acceptance criteria

| Scenario                       | Required outcome                                     |
| ------------------------------ | ---------------------------------------------------- |
| Invalid invoice amount         | Explicit rejection                                   |
| Unknown financial movement     | Rejected                                             |
| Duplicate invoice              | No duplicate liability                               |
| Duplicate expense receipt      | Detected and appropriately resolved                  |
| Unauthorised expense approval  | Prevented                                            |
| Concurrent expense approvals   | Consistent transition                                |
| Partial invoice payment        | Accurate remaining obligation                        |
| Overpayment                    | Unapplied amount or appropriate recoverable position |
| Concurrent payment allocations | No over-allocation                                   |
| Supplier credit note           | Correct application and recognition                  |
| Payment reversal               | Correct restoration of applicable open items         |
| Settlement discount            | Correct eligibility and financial effect             |
| Disputed invoice               | Dispute preserved without false extinguishment       |
| Payment hold                   | Applicable settlement prevented                      |
| Foreign currency invoice       | Original and functional currencies preserved         |
| Accrual followed by invoice    | No duplicate recognised liability                    |
| Supplier advance application   | No duplicate application                             |
| Recurring obligation retry     | No duplicate occurrence                              |
| Large creditor register        | No silent truncation                                 |
| Large expense register         | Complete summaries                                   |
| Historical creditor statement  | Reproducible                                         |
| Sub-cent discrepancy           | Explicitly reported                                  |
| Cross-Book access              | Prevented unless authorised                          |
| Cross-organisation access      | Prevented unless authorised                          |
| Power interruption             | Recoverable                                          |
| Network partition              | Authoritative state protected                        |
| Accounting timeout             | No false recognition confirmation                    |
| Settlement timeout             | No false payment confirmation                        |
| Ledger integration             | No competing financial ledger                        |
| Rust safety                    | No unsafe code                                       |

### PART L — FUNDAMENTAL GUARANTEES

### 87\. Required financial and operational guarantees

| Guarantee       | Payables interpretation                                              |
| --------------- | -------------------------------------------------------------------- |
| Atomicity       | Financially related state changes commit consistently                |
| Consistency     | Obligations, allocations and accounting positions reconcile          |
| Isolation       | Independent organisations and concurrent operations remain protected |
| Durability      | Committed obligations survive failures                               |
| Immutability    | Historical financial evidence remains preserved                      |
| Determinism     | Equivalent inputs and policies produce equivalent outcomes           |
| Idempotency     | Repeated requests do not duplicate obligations or settlements        |
| Traceability    | Every obligation traces to its source                                |
| Recoverability  | Interrupted operations safely reconcile                              |
| Confidentiality | Sensitive creditor and employee information is protected             |
| Accountability  | Approvals and decisions remain verifiable                            |
| Reproducibility | Historical payable positions can be reconstructed                    |

These guarantees must be verified across the entire financial workflow, not merely inside Payables unit tests.

### PART LI — DOCUMENTATION

### 88\. Documentation directory

```text
payables/docs/
├── architecture/
│   ├── overview.md
│   ├── domain-boundaries.md
│   ├── creditor-model.md
│   ├── obligation-model.md
│   ├── purchases-ledger-model.md
│   ├── open-item-model.md
│   ├── invoice-intake-model.md
│   ├── matching-model.md
│   ├── expense-model.md
│   ├── allocation-model.md
│   ├── settlement-model.md
│   ├── payment-planning-model.md
│   ├── ageing-model.md
│   ├── reconciliation-model.md
│   ├── accounting-integration.md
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

### 89\. Independent per-file design requirements

Every implementation file shall have a corresponding independently verifiable design contract containing:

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

The exact format must be reconciled with the repository's applicable `AGENTS.md` and engineering governance requirements.

No implementation file shall exist merely as an empty placeholder for a future feature.

### PART LII — CONSOLIDATED TARGET STRUCTURE

### 90\. Complete crate overview

```text
rust/crates/domains/payables/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── PAYABLES-DESIGN.md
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
│   ├── creditors/
│   ├── obligations/
│   ├── purchases_ledger/
│   ├── open_items/
│   ├── invoice_intake/
│   ├── matching/
│   ├── expenses/
│   ├── employee_advances/
│   ├── travel_expenses/
│   ├── payment_terms/
│   ├── instalments/
│   ├── recurring/
│   ├── accruals/
│   ├── prepayments/
│   ├── adjustments/
│   ├── allocations/
│   ├── settlements/
│   ├── payment_planning/
│   ├── ageing/
│   ├── discounts/
│   ├── penalties/
│   ├── retentions/
│   ├── disputes/
│   ├── holds/
│   ├── recoveries/
│   ├── netting/
│   ├── intercompany/
│   ├── currency/
│   ├── taxation/
│   ├── expenditure_control/
│   ├── accounting/
│   ├── reconciliation/
│   ├── figures/
│   ├── approvals/
│   ├── documents/
│   ├── extraction/
│   ├── security/
│   ├── fraud_evidence/
│   ├── offline/
│   ├── distributed/
│   ├── concurrency/
│   ├── recovery/
│   ├── reporting/
│   ├── analytics/
│   ├── signals/
│   ├── compliance/
│   ├── audit/
│   ├── policies/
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

The proposed decomposition contains 58 top-level source subsystems. These are responsibility boundaries, not a requirement to create unnecessarily fragmented files. Closely related implementations may be consolidated after per-file contract review.

### PART LIII — IMPLEMENTATION ROADMAP

### 91\. Dependency-first implementation sequence

* Repository reconciliation — Inspect all consumers, neighbouring domains, database contracts, ledger interfaces and governance documents.

* Foundation — Establish typed identifiers, models, validation and scoped contracts.

* Legacy correctness — Eliminate silent zero fallbacks, incomplete summaries and unsupported financial movements.

* Creditor management — Establish authoritative creditor relationships and account bindings.

* Obligation management — Implement complete payable lifecycles and accounting recognition integration.

* Open-item management — Establish ledger-backed outstanding obligation projections.

* Invoice intake and matching — Integrate invoices, procurement and receipt evidence.

* Expense management — Strengthen claims, approvals, advances and reimbursements.

* Allocation and settlement — Implement deterministic allocation and confirmed settlement lifecycles.

* Payment planning — Implement configurable terms, ageing, instalments and recurring obligations.

* Advanced obligations — Implement accruals, retentions, discounts, prepayments, disputes and recoveries.

* International operations — Integrate foreign currencies, taxation, intercompany obligations and netting.

* Continuous reporting — Implement reconciled creditor views and historical reporting.

* Security and distributed operation — Verify scoped authority, concurrency, offline operation and federation.

* Resilience and migration — Verify interrupted operations, historical preservation and compatibility.

* Production assurance — Complete conformance testing, benchmarks, per-file contracts and readiness verification.

### PART LIV — ULTIMATE CHARACTERISTICS

### 92\. Target capabilities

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

Creditor management

Obligation management

Purchases ledger control

Open-item management

Invoice matching

Expense claims

Employee reimbursements

Supplier advances

Accrued obligations

Payment allocation

Payment planning

Recurring obligations

Instalment management

Retention management

Credit note management

Dispute management

Intercompany reconciliation

Continuous reporting

Zero-trust integration

Privacy-first

Auditable

Resource-aware

Database-neutral

Extensible

Interoperable

Backward-compatible

Safe Rust

These are target characteristics, not verified capabilities of the current implementation.

### PART LV — FINAL ASSESSMENT

### 93\. Repository verification status

| Requirement                           | Status                  |
| ------------------------------------- | ----------------------- |
| Existing Payables directory           | Verified                |
| Package manifest                      | Verified                |
| lib.rs                                | Retrieved and inspected |
| expenses.rs                           | Retrieved               |
| purchases_ledger.rs                   | Retrieved in sections   |
| Existing public function inventory    | Inspected               |
| Existing financial limitations        | Identified              |
| Expanded target architecture          | Specified               |
| Cross-crate dependency reconciliation | Outstanding             |
| Independent per-file design contracts | Outstanding             |
| Implementation                        | Not performed           |
| Compilation and testing               | Not performed           |
| D4 freeze                             | Outstanding             |

### 94\. Final architectural distinction

| Question                                     | Authoritative component |
| -------------------------------------------- | ----------------------- |
| Who does the organisation owe?               | Payables                |
| What is the underlying obligation?           | Payables                |
| What invoice supports the obligation?        | Invoicing               |
| What goods were ordered?                     | Procurement             |
| What goods were received?                    | Inventory               |
| When is payment due?                         | Payables                |
| How should payment be allocated?             | Payables                |
| Is funding available?                        | Treasury                |
| How should the liability be recognised?      | Accounting              |
| What is the authoritative financial balance? | Ledger Core             |
| How is financial integrity guaranteed?       | Ledger Core             |
| How are concurrent operations executed?      | Runtime                 |
| How are records persisted?                   | Database adapters       |
| How are distributed records synchronised?    | Offline Sync            |

Payables owns the obligation lifecycle. Accounting owns financial recognition. Treasury owns liquidity and settlement evidence. Ledger Core owns financial transaction integrity.



## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 091 implementation handoff reconciliation.** Preserve employee claim workflow and keep owner funding and mixed-use receipt classification distinct. See [operation contracts](../../../../review/BATCH-091-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-091-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 081 implementation handoff reconciliation.** Contract termination or vendor promise alone does not create a journal or settlement. See [operation contracts](../../../../review/BATCH-081-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-081-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 080 implementation handoff reconciliation.** Retain supplier bill identity and qualify matching service coverage independently of estimation. See [operation contracts](../../../../review/BATCH-080-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-080-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 079 implementation handoff reconciliation.** Version the partial approval lifecycle separately from legacy status updates and summaries. See [operation contracts](../../../../review/BATCH-079-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-079-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 074 implementation handoff reconciliation.** An installment cannot create and settle a duplicate ordinary vendor liability when the approved lease owner supplies the existing obligation. See [operation contracts](../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 071 implementation handoff reconciliation.** A consigned receipt is not a purchase or automatic vendor payable; owner obligation needs independently approved terms and eligible sale evidence. See [operation contracts](../../../../review/BATCH-071-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-071-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 066 implementation handoff reconciliation.** Company B liability and permitted offsets require their own owner evidence; neither customer invoice nor group pair updates AP. See [operation contracts](../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 064 implementation handoff reconciliation.** Price amendment, disputed claim, recognized obligation and settlement must be independently scoped and versioned. See [operation contracts](../../../../review/BATCH-064-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-064-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 063 implementation handoff reconciliation.** Migrate qualified unpaid obligations and independently tracked credits once; opening balance import is not disbursement or invoice issuance. See [operation contracts](../../../../review/BATCH-063-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-063-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 061 implementation handoff reconciliation.** Explain AP opening, activity and closing at the same authoritative cut; invoice labels are not durable liability or settlement proof. See [operation contracts](../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** Separate original bill, unused advance, commercial note and independent payment. Apply exact capacities under one owner. Preserve pinned creditor transaction replay and legacy reconciled profile without silently substituting it for these qualified AP operations. See [operation contracts](../../../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** An unexplained stock shortage is not a supplier return, credit, approved dispute or change in AP position without separate accepted evidence. See [operation contracts](../../../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** Preserve legacy invoice/debit/payment/refund polarity and separate tolerance behaviors. Proposed exact three-way matching with partial-policy admission is a separate profile, not a redefinition of creditor balance replay. See [operation contracts](../../../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Supplier dispatch, qualified credit evidence and AP application are different stages; retain supplier polarity and distinguish it from AR. See [operation contracts](../../../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** Keep supplier settlement observations, approved allocations and outstanding balances separately evidenced; do not net across counterparty roles. See [operation contracts](../../../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 042 reconciliation.** Added 20 [path-mapped candidate designs](../../../../review/BATCH-042-EXACT-DESIGN-INDEX.md) and a separate [synthetic acceptance register](../../../../review/BATCH-042-ACCEPTANCE-INDEX.md). AP operational reconciliation stays distinct from bank/payment observations, Accounting and durable Ledger posting. Keep original obligation, settlement and evidence identities. Readiness remains NotRun until existing behavior and target acceptance are checked. Existing master content is retained verbatim.

**Batch 114 reconciliation.** Separate observation, cash match and obligation application; retain credit, original rate basis and exact compared cuts. See [depth review](../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md).

**Batch 115 reconciliation.** A staff claim approval is not a liability or settlement; record exact observed and applied amounts separately. See [depth review](../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md).


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns cross-module design for claims, obligations and external repayment evidence. The original design below is preserved from the repository.

# Does not own

This file does not own upstream sources, grant issuance, journal durability, or independent settlement.

# Invariants

Observed pinned source `rust/crates/domains/payables/src/purchases_ledger.rs:217` (`pub fn creditor_account(`): The purchases ledger has a creditor-specific account projection separate from control-account summary.

Revision 62 source observation at 2187ba166dcc (blob 9b6905bfca53564141d436069741dcbb293197af): Payables has separate purchases-ledger and expense paths.

Proposed qualified behavior: Qualified payment due hinges on approved obligation and application, not custody or matching alone; preserve explicit discrepancy for USD 2.50 fixture.

Revision 57 source observation at 2187ba166dcc (blob 9b6905bfca53564141d436069741dcbb293197af): The design separately describes creditor records, invoices, matching and settlement.

Proposed qualified behavior: Bind approved supplier bill, received evidence and credit/payment allocation to exact revisions and scope; payment evidence is not application or posting.

Revision 47 source observation at 2187ba166dcc (blob 9b6905bfca53564141d436069741dcbb293197af): Payables contains expenses and creditor ledger.

Proposed protected behavior: Apply verified remittance only to named obligations under exact currency and immutable cut; paid label requires owner application.

Revision 31 source observation at 2187ba166dcc (blob 9b6905bfca53564141d436069741dcbb293197af): The pinned purchases ledger supports projections and due planning; those are not proof of settlement.

Proposed protected behavior: Protect supplier liability against duplicate purchase and vendor bill recognition. Apply external cash, supplier credit and advance consumption as different owner outcomes under the same currency and scope. Overpayment remains separately held for review and does not automatically trigger a refund or transfer.

Revision 19, source observation at 2187ba166dcc (Git blob 9b6905bfca53564141d436069741dcbb293197af): The preserved design includes both expense claims and supplier purchases; current claim state alone is not a liability journal.

Proposed protected behavior: Model approval, liability, external observation and applied settlement as independent events. For a USD60 claim with USD45 approved, recognize USD45, show USD45 owed after observing USD30 until it is validly allocated, then show USD15. Preserve declined USD15 and original artifacts. Reject overspend across parallel applications.

Preserve existing behavior and public names unless separate migration evidence qualifies a change.

Reconciliation rule: Preserve each creditor record and exact item identity at the chosen cut rather than merging by balance or label.

# Integration

```text
scoped owner evidence
   ↓
rust/crates/domains/payables/PAYABLES-DESIGN.md
   ↓
authorized consumer
```

# Scalability

No semantic limit is imposed on eligible records or exact quantity precision. Bound working sets by explicit per-scope budgets.

# Determinism

Freeze policy and evidence versions; order scoped effects by stable identity.

# Resource safety

Use Safe Rust and native concurrency in the implementation. Do not keep database locks during external lookups.

# Errors

Refusal, stale revision, conflict and unknown outcome have separate meanings.

# Serialization

Encode scoped order or job identities, exact quantities and units, source versions and independent owner receipts.

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Protected representation: Link original bill, recognition receipt, observed payment or credit and immutable scoped allocation ID, with exact outstanding balance readback.

Protected representation: Use immutable source IDs, linked per-line decision evidence, noncustodial settlement receipts, and typed obligation kind. Existing expense-summary total remains page-scoped.

Keep typed scope, exact values and immutable evidence identifiers.

# Testing

File-specific proposed acceptance (NotRun): Read two creditor account histories with equal sums but different item IDs and currencies; retain separate histories and no inferred correspondence.

Proposed acceptance IDs PMX03, PMX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IRX02, IRX05, IRX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OS06, OS08, OS09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs PO04, PO07, PO08, PO09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs PR07, PR08, PR09, PR10, PR11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Keep compatibility tests passing. Proposed cases are NotRun.


---

[Original pinned companion retained verbatim above.]

### Revision 81: Supplier matching and settlement application

**Status:** proposed; SP81 acceptance cases NotRun.

- Match independently identified supplier invoice, active contract/order, accepted quantities and required inspection before qualifying precise portions. For ten units at USD 2 with seven accepted, qualify USD 14 and retain USD 6 discrepancy. A received but quarantined item is not eligible. An authorized exception changes only the explicit allowed amount and never edits physical receipt evidence.
- Separate payable creation, budget reservations, holds, internal authorized proposal, observed settlement, verified cash, discount, withholding, application and ledger posting. Hold release requires current independently authorized evidence and does not release unrelated amounts. No module initiates payment. Closing USD 100 with USD 85 cash, USD 5 discount and USD 10 withholding requires each authorized independent component and one conserved native application.
- Enforce original operation digest plus both source and obligation capacity at commit, saving exact outcome with application. Read-only previews are explicitly non-mutating. Resolve lost replies by original reference; reversal relies on independent authoritative evidence. Preserve legacy running balances as historical compatibility views, and verify source scope on migration and rebuild. Missing or unknown evidence must not appear as a paid or zero residual state.

## Rev159: Payables file-level implementation readiness

The pinned map contains 1,179 Rust paths. This overlay adds the remaining 1,104 colocated contracts and preserves original source and design content. [Acceptance and compatibility](PAYABLES-ACCEPTANCE-159.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.
