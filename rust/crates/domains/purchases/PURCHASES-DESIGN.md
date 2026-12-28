**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — Universal Purchases Management Infrastructure

### PURCHASES-DESIGN.md

| Specification               | Definition                                                   |
| --------------------------- | ------------------------------------------------------------ |
| Repository                  | Benwellonedge28/Vimbai                                       |
| Target directory            | rust/crates/domains/purchases/                               |
| Proposed package            | vimbai_service_purchases                                     |
| Architectural layer         | Business domain                                              |
| Implementation              | Safe Rust                                                    |
| Target design readiness     | D4                                                           |
| Architecture                | Modular, deterministic, concurrent and resilient             |
| Deployment                  | Offline-first, local, self-hosted, distributed and federated |
| Operational authority       | Purchase transactions and acquisition reconciliation         |
| Financial posting authority | Ledger Core                                                  |
| Scalability                 | Individuals to international organisations                   |
| Design status               | Proposed architecture                                        |

Vimbai Purchases shall provide universal infrastructure for recording, validating, administering, controlling and reconciling the acquisition of goods, services, assets, commodities, rights and other economic resources.

It shall support everything from an individual purchasing bread at a local shop to a multinational organisation processing millions of purchase transactions across independent suppliers, jurisdictions, currencies and operating facilities.

Purchases must not become another Procurement, Payables, Inventory, Costing, Accounting or Ledger Core implementation.

### Part I — Repository verification

### 1\. Actual repository inspection

I accessed the repository through the Mukandara Repository Manager and inspected all four pages of the business domain directory inventory.

The inspection is pinned to commit:

```text
a38feae471ea66db0c4b0e54ca6db7250420128c
```

[View the inspected repository](https://github.com/Benwellonedge28/Vimbai/tree/a38feae471ea66db0c4b0e54ca6db7250420128c/rust/crates/domains).

The complete inventory contains 337 directory and file entries.

| Component            | Verified repository status        |
| -------------------- | --------------------------------- |
| domains/purchases/   | Not present                       |
| domains/procurement/ | Design document present           |
| domains/payables/    | Implementation and design present |
| domains/invoicing/   | Implementation and design present |
| domains/accounting/  | Implementation and design present |
| domains/inventory/   | Design document present           |
| domains/assets/      | Implementation and design present |
| domains/costing/     | Implementation and design present |
| domains/contracts/   | Design document present           |
| domains/catalogue/   | Design document present           |
| domains/logistics/   | Design document present           |
| domains/sales/       | Design document present           |
| domains/taxation/    | Implementation and design present |
| domains/budgeting/   | Implementation and design present |

The previously designed Logistics domain is now present in the repository as `LOGISTICS-DESIGN.md`.

More importantly, the repository already contains:

```text
rust/crates/domains/payables/src/purchases_ledger.rs
rust/crates/domains/payables/src/expenses.rs
rust/crates/domains/accounting/src/expenses.rs
rust/crates/domains/accounting/src/subsidiary_journals.rs
rust/crates/domains/accounting/src/aged_payables.rs
```

Purchases is therefore not an entirely new business capability. A separate Purchases crate must consolidate or coordinate existing responsibilities without creating competing purchase records, supplier balances or accounting journals.

### 2\. Existing implementation findings

### 2.1 Purchases ledger

I inspected the opening section of:

```text
rust/crates/domains/payables/src/purchases_ledger.rs
```

The existing file contains 36,494 characters of Rust source and implements creditor transactions, creditor balances, control account summaries and reconciliation.

The following issues are visible in the inspected implementation:

| Existing behaviour                                                 | Required correction                                          |
| ------------------------------------------------------------------ | ------------------------------------------------------------ |
| Creditor transactions retrieved with a fixed 2,000-record limit    | Complete, paginated and indexed retrieval                    |
| Unknown transaction types accepted                                 | Validated transaction classifications                        |
| Discounts recorded without changing creditor balances              | Correct settlement discount semantics                        |
| Refunds always classified as reducing creditor balances            | Determine the correct effect from the underlying transaction |
| Reconciliation differences below one cent accepted                 | Explicit, currency-aware reconciliation policies             |
| Missing amount can become zero                                     | Require valid amounts where economically necessary           |
| Running balance calculated before writing                          | Verify transactional isolation and concurrent correctness    |
| Zero-movement transaction can receive an increased stamped balance | Reconcile recorded balances with replayed balances           |

The last finding is particularly important. The current `record_transaction()` uses `direction >= 0` when calculating the recorded balance. However, the movement function returns zero for discounts and unknown transaction types. Consequently, the stamped balance may disagree with the replayed balance.

These issues must be corrected within Payables. Moving this implementation into Purchases without addressing its financial semantics would merely relocate the problems.

### 2.2 Existing expense tracking

The inspected `payables/src/expenses.rs` contains:

* Employee expense claims.

* Approval and rejection.

* Expense categorisation.

* Expense summaries.

* Book-scoped persistence.

It also contains nine fixed expense categories, a fixed maximum page size of 1,000, a default USD currency and a lossy floating-point conversion for positive-amount validation.

Purchases shall reference approved employee expense claims when they represent acquisitions made on behalf of an organisation. It shall not introduce another employee reimbursement system.

### 2.3 Existing accounting purchases journals

I inspected the opening section of:

```text
rust/crates/domains/accounting/src/subsidiary_journals.rs
```

This file contains 110,505 characters of Rust source and already implements accounting documents and subsidiary journal functionality.

The source explicitly documents several legacy behaviours that require correction:

| Existing behaviour                                               | Required treatment                                      |
| ---------------------------------------------------------------- | ------------------------------------------------------- |
| Historically fixed chart account numbers                         | Resolve accounts through authoritative account purposes |
| Purchase returns can debit purchases returns and credit payables | Correct recognition and reversal semantics              |
| Payable document balances assume no payments                     | Reconcile actual settlement allocations                 |
| Documents considered overdue after 30 days                       | Use contractual due dates and applicable terms          |
| Tax account selection can rely on account names                  | Use authoritative tax-account mappings                  |

Some account-resolution improvements are already visible in the inspected source. A complete function-level audit is required to determine which documented legacy behaviours remain active.

Purchases shall not reproduce these journals. Accounting must retain responsibility for accounting treatment, with Ledger Core retaining posting integrity.

### 2.4 Existing accounting expenses

The inspected `accounting/src/expenses.rs` already provides functionality for:

* Paid and unpaid expenses.

* Tax-inclusive amounts.

* Cashbook and ledger integration.

* Foreign-currency expenses.

* Duplicate-reference protection.

* Expense request fingerprinting.

Purchases must reuse these financial pathways rather than introduce another expense journal.

### 2.5 Existing Procurement design

The existing `PROCUREMENT-DESIGN.md` explicitly covers the acquisition of goods, services, works, assets and commodities, including simple household purchases.

This creates a significant architectural overlap.

A separate Purchases crate is justified only if its authority is explicitly narrowed to executed acquisition transactions and their operational reconciliation, while Procurement owns sourcing, supplier selection and acquisition commitments.

Without this distinction, Purchases should remain a module within Procurement rather than becoming an independent crate.

### 2.6 Existing Payables design

The existing `PAYABLES-DESIGN.md` explicitly preserves the purchases ledger and employee expense tracking services while expanding financial obligation management.

Therefore:

* Purchases shall own acquisition transaction evidence.

* Payables shall own creditor obligations and settlement allocations.

* Accounting shall own financial recognition.

* Ledger Core shall own authoritative journal commitments.

The existing `purchases_ledger.rs` shall remain within Payables unless an approved architectural migration establishes a different responsibility.

### Part II — Architectural purpose

### 3\. Distinguishing Procurement, Purchases and Payables

### Procurement

Before acquisition

Supplier sourcing, requisitions, quotations, tenders, negotiation and purchase orders.

### Purchases

Acquisition execution

Actual purchase records, supplier documents, acquisition evidence, matching, adjustments and returns.

### Payables

Financial obligations

Creditor balances, outstanding liabilities, due dates, settlement allocations and reconciliation.

### Accounting and Ledger Core

Financial recognition and commitment

Account determination, accounting treatment, authoritative postings and financial integrity.

These are logical responsibilities, not a mandatory sequential workflow. A simple cash purchase may bypass formal Procurement and have no outstanding payable.

### 4\. Responsibility boundaries

| Function                           | Authoritative owner |
| ---------------------------------- | ------------------- |
| Purchase requisitions              | Procurement         |
| Supplier sourcing                  | Procurement         |
| Supplier qualification             | Procurement         |
| Tendering                          | Procurement         |
| Purchase orders                    | Procurement         |
| Commercial agreements              | Contracts           |
| Actual acquisition transactions    | Purchases           |
| Purchase receipt evidence          | Purchases           |
| Received supplier invoice matching | Purchases           |
| Purchase transaction amendments    | Purchases           |
| Purchase return coordination       | Purchases           |
| Stock quantities and movements     | Inventory           |
| Physical shipment coordination     | Logistics           |
| Product and service definitions    | Catalogue           |
| Fixed asset registration           | Assets              |
| Cost allocation                    | Costing             |
| Tax determination                  | Taxation            |
| Supplier liabilities               | Payables            |
| Employee expense claims            | Payables            |
| Budget availability                | Budgeting           |
| Cash and liquidity administration  | Treasury            |
| Financial recognition              | Accounting          |
| Financial posting integrity        | Ledger Core         |
| Ledger reconciliation              | Ledger Services     |
| Financial statements               | Reporting           |

### 5\. Universal purchasing environments

Purchases shall support:

| Environment                 | Acquisition examples                 |
| --------------------------- | ------------------------------------ |
| Personal                    | Groceries, clothing, airtime         |
| Household                   | Food, utilities, furniture           |
| Sole trader                 | Merchandise and business supplies    |
| Community                   | Shared resources and equipment       |
| Retail                      | Stock for resale                     |
| Wholesale                   | Bulk merchandise                     |
| Manufacturing               | Raw materials and components         |
| Agriculture                 | Seeds, fertiliser and equipment      |
| Transport                   | Fuel, tyres and spare parts          |
| Construction                | Materials and subcontracted services |
| Healthcare                  | Medical supplies and equipment       |
| Government                  | Public goods, works and services     |
| Education                   | Books, equipment and supplies        |
| Financial institutions      | Operational services and assets      |
| Nonprofit                   | Programme supplies and relief goods  |
| International organisations | Multijurisdictional acquisitions     |

The same core acquisition model shall support all these environments through configurable policies, classifications and capability profiles.

### Part III — Mandatory architectural rules

### 6\. Dependency architecture

I read the complete current `docs/architecture/dependency-rules.md` at the inspected commit.

The repository's R5 rule prohibits direct dependencies between sibling business domains.

Purchases may use approved components from:

```text
rust/crates/common/
rust/crates/kernel/
rust/crates/calculations/
rust/crates/platform/
rust/crates/adapters/
```

However, Purchases shall not directly import Procurement, Payables, Accounting, Inventory, Assets or other sibling domains.

Application shall compose the cross-domain operations.

Direct purchase

Procurement order

Contract acquisition

Application orchestration

### Purchases

Acquisition · Documents · Matching · Adjustments · Returns

Inventory

Assets

Payables

Taxation

Costing

Budgeting

### Accounting

Recognition and measurement

### Ledger Core

Sole posting integrity authority

The diagram represents logical collaboration through Application, not direct crate imports.

### 7\. Prohibited duplication

Purchases shall not contain independent implementations of:

* Double-entry bookkeeping and financial ledgers.

* Purchase requisitions, tenders and purchase orders.

* Supplier master records and product catalogues.

* Creditor balances and payment allocation.

* Employee expense claims.

* Inventory quantities and valuation.

* Asset registration and depreciation.

* Tax calculation and statutory reporting.

* Budget balances and appropriation controls.

* Financial exchange-rate calculation.

* General-purpose workflow execution.

* Database engines, cryptography and authentication.

* External financial transaction execution.

Purchases shall own acquisition-specific business facts, decisions, lifecycle management and reconciliation.

### Part IV — Comprehensive directory architecture

### 8\. Proposed complete crate structure

```text
rust/crates/domains/purchases/
├── Cargo.toml
├── README.md
├── PURCHASES-DESIGN.md
├── PURCHASES-CONTRACT.md
├── PURCHASES-INVARIANTS.md
├── PURCHASES-INTEGRATION.md
├── PURCHASES-SECURITY.md
├── PURCHASES-MIGRATION.md
├── PURCHASES-VERIFICATION.md
│
├── src/
│   ├── lib.rs
│   ├── foundation/
│   ├── context/
│   ├── policies/
│   ├── profiles/
│   ├── classifications/
│   ├── purchases/
│   ├── purchase_lines/
│   ├── suppliers/
│   ├── direct_purchases/
│   ├── cash_purchases/
│   ├── credit_purchases/
│   ├── mixed_settlement/
│   ├── order_based_purchases/
│   ├── contract_based_purchases/
│   ├── recurring_purchases/
│   ├── goods/
│   ├── services/
│   ├── works/
│   ├── assets/
│   ├── intangible_resources/
│   ├── commodities/
│   ├── expenses/
│   ├── non_monetary/
│   ├── intercompany/
│   ├── international/
│   ├── digital_purchases/
│   ├── receipts/
│   ├── supplier_invoices/
│   ├── supporting_documents/
│   ├── capture/
│   ├── pricing/
│   ├── discounts/
│   ├── rebates/
│   ├── supplementary_charges/
│   ├── purchase_terms/
│   ├── matching/
│   ├── discrepancies/
│   ├── acceptance/
│   ├── inspections/
│   ├── advances/
│   ├── deposits/
│   ├── retentions/
│   ├── instalments/
│   ├── returns/
│   ├── debit_notes/
│   ├── credit_notes/
│   ├── adjustments/
│   ├── cancellations/
│   ├── disputes/
│   ├── inventory_integration/
│   ├── assets_integration/
│   ├── procurement_integration/
│   ├── costing_integration/
│   ├── taxation_integration/
│   ├── currency_integration/
│   ├── budgeting_integration/
│   ├── payables_integration/
│   ├── settlement_integration/
│   ├── accounting_integration/
│   ├── environmental_integration/
│   ├── controls/
│   ├── approvals/
│   ├── lifecycle/
│   ├── evidence/
│   ├── reconciliation/
│   ├── integration/
│   ├── persistence/
│   ├── queries/
│   ├── projections/
│   ├── analytics/
│   ├── intelligence/
│   ├── events/
│   ├── offline/
│   ├── synchronisation/
│   ├── concurrency/
│   ├── distributed/
│   ├── federation/
│   ├── resilience/
│   ├── recovery/
│   ├── security/
│   ├── privacy/
│   ├── compliance/
│   ├── interoperability/
│   ├── migration/
│   ├── diagnostics/
│   ├── performance/
│   └── verification/
│
├── config/
├── schemas/
├── fixtures/
├── tests/
├── benches/
├── examples/
├── verification/
├── evidence/
└── docs/
```

This represents the proposed mature architecture. All directories are new because the target crate does not currently exist.

Implementation shall introduce directories when they contain substantive functionality. Empty modules, placeholder files and unnecessary abstractions shall not be created simply to reproduce this tree.

### Part V — Foundations

### 9\. Foundation

```text
src/foundation/
├── mod.rs
├── identifiers.rs
├── references.rs
├── errors.rs
├── results.rs
├── revisions.rs
├── invariants.rs
├── quantities.rs
├── monetary_references.rs
├── effective_dates.rs
├── provenance.rs
└── validation.rs
```

Responsibilities include purchase-specific identifiers, validated acquisition types, revision semantics, errors and invariants.

Shared money, dates, currencies, measurements and identifiers shall reuse Common.

### 10\. Context

```text
src/context/
├── mod.rs
├── book.rs
├── organisation.rs
├── department.rs
├── facility.rs
├── buyer.rs
├── actor.rs
├── jurisdiction.rs
├── purchase_context.rs
├── authority_evidence.rs
└── validation.rs
```

Every authoritative purchase must have an explicit Book and applicable ownership context.

An organisation identifier supplied by a client must not constitute proof of access authority.

### 11\. Purchase policies

```text
src/policies/
├── mod.rs
├── policy_definition.rs
├── policy_registry.rs
├── policy_resolution.rs
├── effective_policy.rs
├── direct_purchase_policy.rs
├── documentation_policy.rs
├── matching_policy.rs
├── acceptance_policy.rs
├── tolerance_policy.rs
├── adjustment_policy.rs
├── returns_policy.rs
├── approval_policy.rs
├── offline_policy.rs
├── retention_policy.rs
└── validation.rs
```

Policies must be versioned, effective-dated and configurable.

Historical purchases shall remain reproducible under the policies applicable when they were processed.

### 12\. Purchase profiles

```text
src/profiles/
├── mod.rs
├── definition.rs
├── registry.rs
├── applicability.rs
├── resolution.rs
├── personal/
│   ├── mod.rs
│   └── requirements.rs
├── household/
│   ├── mod.rs
│   └── requirements.rs
├── commercial/
│   ├── mod.rs
│   └── requirements.rs
├── industrial/
│   ├── mod.rs
│   └── requirements.rs
├── public_sector/
│   ├── mod.rs
│   └── requirements.rs
├── nonprofit/
│   ├── mod.rs
│   └── requirements.rs
└── validation.rs
```

Profiles shall compose generic purchasing capabilities. Industry-specific rules shall be represented through authorised data rather than separate purchasing engines.

### 13\. Purchase classifications

```text
src/classifications/
├── mod.rs
├── acquisition_classification.rs
├── purpose_classification.rs
├── resource_classification.rs
├── commercial_classification.rs
├── settlement_classification.rs
├── expenditure_reference.rs
├── accounting_classification_reference.rs
└── validation.rs
```

Purchase classification must distinguish the operational purpose of an acquisition from its financial recognition.

Buying a computer does not automatically establish whether it is inventory, equipment or an expense. Its intended use and applicable accounting policy determine the financial treatment.

### Part VI — Core purchase management

### 14\. Purchase transactions

```text
src/purchases/
├── mod.rs
├── purchase.rs
├── purchase_reference.rs
├── purchase_type.rs
├── purchase_revision.rs
├── purchase_source.rs
├── purchase_purpose.rs
├── purchase_date.rs
├── acquisition_date.rs
├── participants.rs
├── creation/
│   ├── mod.rs
│   ├── create_draft.rs
│   ├── create_direct.rs
│   ├── create_from_order.rs
│   ├── create_from_contract.rs
│   └── create_from_document.rs
├── amendments/
│   ├── mod.rs
│   ├── amend_draft.rs
│   ├── amend_quantity.rs
│   ├── amend_price_evidence.rs
│   └── correction_request.rs
├── confirmation.rs
├── completion.rs
├── closure.rs
└── validation.rs
```

A purchase shall represent an identifiable acquisition transaction supported by operational and commercial evidence.

A purchase order is not itself proof that an acquisition occurred.

A supplier invoice is not necessarily proof that goods or services were received.

A settlement is not necessarily proof that the underlying acquisition was correctly recognised.

### 15\. Purchase lines

```text
src/purchase_lines/
├── mod.rs
├── purchase_line.rs
├── line_identifier.rs
├── item_reference.rs
├── description.rs
├── quantity.rs
├── unit_reference.rs
├── price_evidence.rs
├── discount_evidence.rs
├── charge_evidence.rs
├── tax_evidence.rs
├── allocation_reference.rs
├── receipt_reference.rs
├── acceptance_reference.rs
├── return_reference.rs
├── line_revision.rs
└── validation.rs
```

Each purchase line must preserve its original commercial terms and relevant resource identity.

Purchases shall support multiple goods, services, assets and expenditure classifications within one transaction.

### 16\. Supplier references

```text
src/suppliers/
├── mod.rs
├── supplier_reference.rs
├── supplier_snapshot.rs
├── supplier_identity_evidence.rs
├── supplier_document_identity.rs
├── supplier_account_reference.rs
├── supplier_terms_reference.rs
├── qualification_reference.rs
├── related_party_reference.rs
└── validation.rs
```

Purchases shall not create a competing supplier master database.

Procurement and the applicable identity authorities shall supply supplier records. Purchases shall retain historical snapshots necessary to reproduce transactions.

### Part VII — Purchasing methods

### 17\. Direct purchases

```text
src/direct_purchases/
├── mod.rs
├── direct_purchase.rs
├── purchase_intent.rs
├── immediate_acquisition.rs
├── supplier_observation.rs
├── receipt_capture.rs
├── purchase_confirmation.rs
├── authority_requirements.rs
└── validation.rs
```

Direct purchases shall support transactions that do not require formal procurement orders.

Examples include buying groceries, purchasing fuel, paying for airtime and acquiring ordinary office supplies.

The absence of a purchase order shall not automatically invalidate a legitimate purchase.

### 18\. Cash purchases

```text
src/cash_purchases/
├── mod.rs
├── cash_purchase.rs
├── settlement_observation.rs
├── cash_account_reference.rs
├── receipt_reference.rs
├── change_received_evidence.rs
├── immediate_settlement.rs
└── reconciliation.rs
```

A cash purchase may be immediately settled without establishing an outstanding supplier liability.

Purchases shall provide the relevant facts to Accounting and the appropriate settlement authority.

### 19\. Credit purchases

```text
src/credit_purchases/
├── mod.rs
├── credit_purchase.rs
├── supplier_credit_reference.rs
├── credit_terms_reference.rs
├── due_date_evidence.rs
├── liability_recognition_request.rs
├── payable_reference.rs
└── reconciliation.rs
```

Payables shall remain responsible for creditor balances, outstanding amounts and settlement allocations.

### 20\. Mixed settlement purchases

```text
src/mixed_settlement/
├── mod.rs
├── settlement_components.rs
├── immediate_component.rs
├── deferred_component.rs
├── advance_component.rs
├── non_monetary_component.rs
├── settlement_evidence.rs
└── reconciliation.rs
```

Purchases shall support acquisitions settled through multiple methods without creating another settlement engine.

### Illustrative mixed purchase

### Purchase settlement illustration

Purchase total

### $1,000

Amount settled immediately

### $300

Settled immediately

### $300

Deferred amount

### $700

Illustrative amounts only. Actual liability and settlement recognition must be confirmed by the financial authorities.

### 21\. Order-based purchases

```text
src/order_based_purchases/
├── mod.rs
├── purchase_order_reference.rs
├── order_line_reference.rs
├── approved_terms_snapshot.rs
├── acquisition_against_order.rs
├── partial_acquisition.rs
├── excess_acquisition.rs
├── order_amendment_reference.rs
├── remaining_commitment_reference.rs
└── reconciliation.rs
```

Procurement owns purchase orders and their commitments.

Purchases shall link actual acquisitions against those orders without independently changing ordered quantities.

### 22\. Contract-based purchases

```text
src/contract_based_purchases/
├── mod.rs
├── contract_reference.rs
├── obligation_reference.rs
├── milestone_reference.rs
├── call_off_reference.rs
├── contractual_price_reference.rs
├── acquisition_evidence.rs
├── contract_variation_reference.rs
└── reconciliation.rs
```

Contracts remains authoritative for contractual terms, rights and obligations.

### 23\. Recurring purchases

```text
src/recurring_purchases/
├── mod.rs
├── recurring_purchase_reference.rs
├── recurrence_requirements.rs
├── schedule_reference.rs
├── occurrence_identity.rs
├── expected_acquisition.rs
├── actual_acquisition.rs
├── missed_occurrence.rs
├── duplicate_occurrence.rs
└── reconciliation.rs
```

Recurring purchases shall support utilities, subscriptions, rental services, maintenance agreements and periodic supplies.

Automation and Calendar shall provide scheduling infrastructure. A scheduled occurrence shall not automatically establish an actual acquisition.

### Part VIII — Acquired resource categories

### 24\. Goods purchases

```text
src/goods/
├── mod.rs
├── goods_purchase.rs
├── merchandise_reference.rs
├── materials_reference.rs
├── consumables_reference.rs
├── spare_parts_reference.rs
├── lot_reference.rs
├── serial_reference.rs
├── quantity_evidence.rs
├── receipt_requirements.rs
├── condition_evidence.rs
└── validation.rs
```

Inventory shall remain authoritative for physical stock movements.

### 25\. Services purchases

```text
src/services/
├── mod.rs
├── service_purchase.rs
├── service_reference.rs
├── service_period.rs
├── service_units.rs
├── deliverable_reference.rs
├── performance_evidence.rs
├── service_acceptance.rs
├── incomplete_service.rs
└── reconciliation.rs
```

Services may be acquired immediately, over time, by milestone or under recurring arrangements.

Invoice receipt shall not automatically establish service completion.

### 26\. Works and construction purchases

```text
src/works/
├── mod.rs
├── works_purchase.rs
├── project_reference.rs
├── work_package_reference.rs
├── progress_evidence.rs
├── certified_work_reference.rs
├── milestone_reference.rs
├── variation_reference.rs
├── retention_reference.rs
└── reconciliation.rs
```

Projects and Contracts shall own project progress, work certification and contractual variations.

Purchases shall coordinate the acquisition transaction supported by those authorities.

### 27\. Asset acquisitions

```text
src/assets/
├── mod.rs
├── asset_purchase.rs
├── equipment_reference.rs
├── property_reference.rs
├── acquisition_cost_evidence.rs
├── installation_cost_evidence.rs
├── commissioning_reference.rs
├── asset_registration_request.rs
├── asset_registration_receipt.rs
└── reconciliation.rs
```

Purchases must not independently determine capitalisation, useful lives, depreciation or impairment.

### 28\. Intangible resources

```text
src/intangible_resources/
├── mod.rs
├── intangible_acquisition.rs
├── software_reference.rs
├── licence_reference.rs
├── intellectual_property_reference.rs
├── contractual_right_reference.rs
├── access_period.rs
├── recognition_evidence.rs
└── reconciliation.rs
```

Assets and Accounting determine whether an acquired intangible resource qualifies for recognition as an asset.

### 29\. Commodity purchases

```text
src/commodities/
├── mod.rs
├── commodity_purchase.rs
├── commodity_reference.rs
├── grade_reference.rs
├── quality_evidence.rs
├── weight_evidence.rs
├── assay_reference.rs
├── benchmark_price_reference.rs
├── contractual_adjustment_reference.rs
└── reconciliation.rs
```

Common Commodities and Units shall provide shared commodity and measurement semantics.

### 30\. Expense-related acquisitions

```text
src/expenses/
├── mod.rs
├── expense_purchase.rs
├── expenditure_purpose.rs
├── operating_expense_reference.rs
├── employee_claim_reference.rs
├── reimbursement_reference.rs
├── supporting_evidence.rs
└── reconciliation.rs
```

The existing Payables employee expense service and Accounting expenses journal shall be reused.

Purchases must not create duplicate reimbursement claims or expense postings.

### Part IX — Special purchasing arrangements

### 31\. Non-monetary purchases

```text
src/non_monetary/
├── mod.rs
├── exchange_acquisition.rs
├── barter_reference.rs
├── exchange_resource_reference.rs
├── consideration_evidence.rs
├── valuation_reference.rs
├── reciprocal_obligation_reference.rs
└── reconciliation.rs
```

Non-monetary acquisitions may include barter, exchanges and mixed monetary and non-monetary consideration.

Valuation and financial recognition belong to the applicable financial authorities.

### 32\. Intercompany purchases

```text
src/intercompany/
├── mod.rs
├── related_entity_reference.rs
├── intercompany_purchase.rs
├── reciprocal_transaction_reference.rs
├── transfer_price_reference.rs
├── delivery_evidence.rs
├── reciprocal_confirmation.rs
├── discrepancy.rs
└── reconciliation.rs
```

Intercompany purchases shall preserve each organisation's independent Book.

Group Accounting owns consolidation and elimination.

A transaction in one organisation must not silently create a committed transaction in another.

### 33\. International purchases

```text
src/international/
├── mod.rs
├── international_purchase.rs
├── origin_jurisdiction.rs
├── destination_jurisdiction.rs
├── trade_terms_reference.rs
├── foreign_currency_reference.rs
├── customs_reference.rs
├── import_duty_reference.rs
├── freight_reference.rs
├── insurance_reference.rs
├── landed_cost_evidence.rs
├── trade_finance_reference.rs
└── reconciliation.rs
```

International purchases shall support multiple currencies, jurisdictions, trade terms and import requirements.

Purchases shall not independently implement customs tariffs, trade finance instruments or currency conversion engines.

### 34\. Digital purchases

```text
src/digital_purchases/
├── mod.rs
├── digital_acquisition.rs
├── digital_resource_reference.rs
├── licence_reference.rs
├── subscription_reference.rs
├── activation_evidence.rs
├── access_entitlement_reference.rs
├── delivery_confirmation.rs
└── reconciliation.rs
```

Digital acquisition shall distinguish contractual entitlement, access activation, service consumption and financial recognition.

### Part X — Receipts and supplier documents

### 35\. Purchase receipts

```text
src/receipts/
├── mod.rs
├── receipt.rs
├── receipt_reference.rs
├── receipt_line.rs
├── receipt_type.rs
├── receipt_date.rs
├── receipt_source.rs
├── goods_receipt_reference.rs
├── service_receipt_reference.rs
├── partial_receipt.rs
├── excess_receipt.rs
├── missing_receipt.rs
├── duplicate_receipt.rs
├── receipt_correction.rs
└── validation.rs
```

A purchase receipt represents acquisition evidence. Physical inventory receipt remains the authority of Inventory.

### 36\. Supplier invoices

```text
src/supplier_invoices/
├── mod.rs
├── supplier_invoice_reference.rs
├── received_invoice.rs
├── invoice_identity.rs
├── invoice_line_evidence.rs
├── invoice_date.rs
├── due_date_evidence.rs
├── currency_evidence.rs
├── amount_evidence.rs
├── tax_evidence.rs
├── invoice_revision.rs
├── duplicate_detection.rs
├── validation_status.rs
├── matching_status.rs
├── approval_status.rs
└── reconciliation.rs
```

Purchases owns the received invoice's acquisition context and matching decisions.

The authoritative financial vendor bill shall remain with the existing Accounting and Payables pathways, subject to their ownership reconciliation.

Purchases must not create a second vendor bill merely to represent the same invoice.

### 37\. Supporting documents

```text
src/supporting_documents/
├── mod.rs
├── document_requirement.rs
├── document_reference.rs
├── receipt_document.rs
├── invoice_document.rs
├── order_document_reference.rs
├── contract_document_reference.rs
├── delivery_document_reference.rs
├── inspection_document_reference.rs
├── customs_document_reference.rs
├── settlement_document_reference.rs
├── document_discrepancy.rs
└── verification.rs
```

Platform Documents shall own document storage, document identities and content integrity.

### 38\. Purchase capture and OCR integration

```text
src/capture/
├── mod.rs
├── manual_capture.rs
├── receipt_capture.rs
├── invoice_capture.rs
├── multimodal_reference.rs
├── extracted_fields.rs
├── extraction_confidence.rs
├── candidate_purchase.rs
├── duplicate_candidate.rs
├── review_requirements.rs
├── user_confirmation.rs
├── correction_evidence.rs
└── validation.rs
```

Users shall be able to photograph receipts, scan supplier invoices, import electronic documents or manually enter purchase details.

Capture receipt or invoice

Extract fields through Multimodal

Validate purchase information

Check for duplicate transactions

Confirm or correct extracted facts

Process through authoritative services

OCR output must not become a financial transaction without applicable validation and authorisation.

The OCR and multimodal engines shall remain in their existing domain.

### Part XI — Commercial purchase amounts

### 39\. Purchase pricing

```text
src/pricing/
├── mod.rs
├── price_evidence.rs
├── unit_price_reference.rs
├── supplier_offer_reference.rs
├── contract_price_reference.rs
├── catalogue_price_reference.rs
├── accepted_price_snapshot.rs
├── quantity_price_reference.rs
├── price_adjustment_evidence.rs
├── price_discrepancy.rs
└── validation.rs
```

Purchases shall preserve the actual accepted commercial price.

Catalogue, Contracts and approved calculation components shall provide pricing definitions and arithmetic.

### 40\. Discounts

```text
src/discounts/
├── mod.rs
├── discount_reference.rs
├── trade_discount_evidence.rs
├── quantity_discount_evidence.rs
├── promotional_discount_evidence.rs
├── contractual_discount_reference.rs
├── settlement_discount_reference.rs
├── discount_allocation_reference.rs
└── reconciliation.rs
```

Trade discounts and settlement discounts must remain distinguishable.

Their financial effects shall be determined by Accounting and Payables.

### 41\. Rebates

```text
src/rebates/
├── mod.rs
├── rebate_agreement_reference.rs
├── rebate_eligibility_evidence.rs
├── volume_rebate_evidence.rs
├── performance_rebate_evidence.rs
├── accumulated_purchase_evidence.rs
├── rebate_claim_reference.rs
├── supplier_confirmation.rs
├── financial_assessment_request.rs
└── reconciliation.rs
```

Purchases shall provide the acquisition facts supporting supplier rebate arrangements.

Contracts owns the agreement. Accounting determines whether and when the rebate affects acquisition cost, income or another financial classification.

### 42\. Supplementary charges

```text
src/supplementary_charges/
├── mod.rs
├── charge_reference.rs
├── freight_reference.rs
├── handling_reference.rs
├── packaging_reference.rs
├── installation_reference.rs
├── insurance_reference.rs
├── customs_reference.rs
├── service_charge_reference.rs
├── allocation_driver_evidence.rs
└── reconciliation.rs
```

Purchases must not automatically capitalise every supplementary charge.

### 43\. Purchase terms

```text
src/purchase_terms/
├── mod.rs
├── terms_snapshot.rs
├── settlement_terms_reference.rs
├── delivery_terms_reference.rs
├── inspection_terms_reference.rs
├── warranty_reference.rs
├── return_terms_reference.rs
├── discount_terms_reference.rs
├── retention_terms_reference.rs
├── jurisdiction_reference.rs
└── validation.rs
```

Historical purchase terms shall remain available even after the supplier or contract terms change.

### Part XII — Purchase matching

### 44\. Matching infrastructure

```text
src/matching/
├── mod.rs
├── matching_context.rs
├── matching_policy.rs
├── matching_requirement.rs
├── matching_result.rs
├── two_way/
│   ├── mod.rs
│   ├── order_invoice_match.rs
│   ├── quantity_comparison.rs
│   └── price_comparison.rs
├── three_way/
│   ├── mod.rs
│   ├── order_invoice_receipt_match.rs
│   ├── receipt_quantity_comparison.rs
│   └── amount_comparison.rs
├── four_way/
│   ├── mod.rs
│   ├── inspection_match.rs
│   ├── acceptance_comparison.rs
│   └── quality_evidence.rs
├── direct/
│   ├── mod.rs
│   ├── receipt_purchase_match.rs
│   └── settlement_evidence_match.rs
├── partial/
│   ├── mod.rs
│   ├── partial_invoice_match.rs
│   ├── partial_receipt_match.rs
│   └── cumulative_match.rs
├── allocation/
│   ├── mod.rs
│   ├── line_allocation.rs
│   ├── receipt_allocation.rs
│   └── invoice_allocation.rs
├── tolerance.rs
├── exceptions.rs
├── approval.rs
├── rematching.rs
└── verification.rs
```

### 45\. Three-way matching

Order

100 units

Receipt

90 units

Invoice

100 units

### Quantity discrepancy

10 invoiced units have not been confirmed as received.

Requires resolution or authorised exception handling.

Matching shall support multiple invoices against one order, multiple receipts against one invoice and partial acquisition across several delivery dates.

Previously matched quantities must not be allocated again without an authorised correction.

### 46\. Interactive purchase matching example

### Purchase matching simulator

Ordered quantity

### 100

Received quantity

### 90

Invoiced quantity

### 100

Illustrative unit price

### $25

Matched quantity

### 90

Matched value

### $2,250

Unmatched invoiced quantity

### 10

Unmatched invoice value

### $250

Quantities require further reconciliation.

This simplified illustration excludes tax, price discrepancies, previous allocations, quality checks and contractual tolerances.

### 47\. Matching outcomes

| Outcome            | Meaning                                            |
| ------------------ | -------------------------------------------------- |
| Matched            | Required evidence agrees                           |
| Partially matched  | Some acquisition quantities or amounts agree       |
| Unmatched          | Required relationships are absent                  |
| Discrepant         | Evidence contains conflicting facts                |
| Awaiting evidence  | Additional documents or confirmations required     |
| Exception approved | An authorised actor accepted a defined discrepancy |
| Rejected           | Matching requirements not satisfied                |
| Superseded         | Replaced by an authorised revised assessment       |

An approved matching exception must preserve the original discrepancy and its approval evidence.

### Part XIII — Discrepancies and acceptance

### 48\. Purchase discrepancies

```text
src/discrepancies/
├── mod.rs
├── discrepancy.rs
├── classification.rs
├── severity.rs
├── quantity_discrepancy.rs
├── price_discrepancy.rs
├── currency_discrepancy.rs
├── tax_discrepancy.rs
├── duplicate_document.rs
├── supplier_discrepancy.rs
├── quality_discrepancy.rs
├── terms_discrepancy.rs
├── missing_evidence.rs
├── resolution.rs
├── exception_approval.rs
└── verification.rs
```

Discrepancies shall remain visible until resolved or explicitly accepted by an authorised actor.

### 49\. Acquisition acceptance

```text
src/acceptance/
├── mod.rs
├── acceptance_requirement.rs
├── acceptance_evidence.rs
├── goods_acceptance.rs
├── service_acceptance.rs
├── works_acceptance.rs
├── partial_acceptance.rs
├── conditional_acceptance.rs
├── rejection.rs
├── acceptance_revision.rs
└── validation.rs
```

Acceptance must remain distinct from physical receipt, legal ownership, supplier invoice approval and financial recognition.

### 50\. Inspection coordination

```text
src/inspections/
├── mod.rs
├── inspection_requirement.rs
├── inspection_reference.rs
├── quantity_inspection.rs
├── condition_inspection.rs
├── quality_evidence.rs
├── compliance_evidence.rs
├── inspection_hold.rs
├── release_evidence.rs
└── reconciliation.rs
```

Purchases shall coordinate inspection requirements without implementing a competing quality management system.

### Part XIV — Advances, deposits and deferred arrangements

### 51\. Purchase advances

```text
src/advances/
├── mod.rs
├── advance_reference.rs
├── advance_requirement.rs
├── advance_settlement_evidence.rs
├── advance_application_request.rs
├── unapplied_advance_reference.rs
├── advance_refund_reference.rs
└── reconciliation.rs
```

An advance to a supplier does not automatically constitute an expense or completed acquisition.

### 52\. Deposits

```text
src/deposits/
├── mod.rs
├── deposit_reference.rs
├── refundable_deposit_reference.rs
├── non_refundable_deposit_reference.rs
├── deposit_terms_reference.rs
├── deposit_application_evidence.rs
├── deposit_recovery_reference.rs
└── reconciliation.rs
```

Accounting determines the recognition and classification of deposits.

### 53\. Retentions

```text
src/retentions/
├── mod.rs
├── retention_terms_reference.rs
├── retention_amount_evidence.rs
├── retention_release_requirement.rs
├── completion_evidence.rs
├── defect_liability_reference.rs
├── release_approval_reference.rs
└── reconciliation.rs
```

Retentions shall support construction, works contracts and other acquisitions involving withheld consideration.

Payables shall remain authoritative for the corresponding outstanding financial obligation.

### 54\. Instalment purchases

```text
src/instalments/
├── mod.rs
├── instalment_terms_reference.rs
├── acquisition_reference.rs
├── settlement_schedule_reference.rs
├── financing_component_reference.rs
├── settlement_evidence.rs
└── reconciliation.rs
```

Purchases must not implement another loan amortisation, interest calculation or debt management engine.

### Part XV — Purchase returns and corrections

### 55\. Purchase returns

```text
src/returns/
├── mod.rs
├── purchase_return.rs
├── original_purchase_reference.rs
├── return_line.rs
├── return_reason.rs
├── return_authorisation.rs
├── quantity_eligibility.rs
├── return_condition.rs
├── supplier_acceptance.rs
├── logistics_reference.rs
├── inventory_return_reference.rs
├── replacement_reference.rs
├── refund_reference.rs
├── supplier_credit_reference.rs
├── completion.rs
└── reconciliation.rs
```

Purchase returns shall preserve their relationship with the original acquisition.

The cumulative returned quantity must not exceed the eligible acquired quantity after considering previous returns and authorised corrections.

### 56\. Debit notes

```text
src/debit_notes/
├── mod.rs
├── debit_note_request.rs
├── debit_note_reference.rs
├── original_document_reference.rs
├── return_evidence.rs
├── overcharge_evidence.rs
├── quantity_adjustment_evidence.rs
├── supplier_acknowledgement.rs
├── financial_effect_reference.rs
└── reconciliation.rs
```

### 57\. Supplier credit notes

```text
src/credit_notes/
├── mod.rs
├── received_credit_note.rs
├── credit_note_reference.rs
├── original_invoice_reference.rs
├── credit_reason.rs
├── amount_evidence.rs
├── tax_adjustment_evidence.rs
├── duplicate_detection.rs
├── matching.rs
├── financial_effect_reference.rs
└── reconciliation.rs
```

A buyer-issued debit note and supplier-issued credit note may describe the same commercial adjustment.

They must not cause duplicate financial reductions.

Document names alone must not determine debit or credit treatment.

### 58\. Purchase adjustments

```text
src/adjustments/
├── mod.rs
├── adjustment.rs
├── original_purchase_reference.rs
├── quantity_adjustment.rs
├── price_adjustment.rs
├── discount_adjustment.rs
├── rebate_adjustment.rs
├── charge_adjustment.rs
├── tax_adjustment_reference.rs
├── currency_adjustment_reference.rs
├── classification_correction.rs
├── adjustment_approval.rs
└── reconciliation.rs
```

Confirmed historical purchase records shall not be silently overwritten.

Corrections shall use authorised revisions, adjustments or reversal references as appropriate.

### 59\. Purchase cancellations

```text
src/cancellations/
├── mod.rs
├── cancellation_request.rs
├── cancellation_reason.rs
├── draft_cancellation.rs
├── unfulfilled_cancellation.rs
├── partial_cancellation.rs
├── authority_evidence.rs
├── compensation_requirements.rs
├── cancellation_confirmation.rs
└── reconciliation.rs
```

Cancelling a purchase that has already affected Inventory, Payables or Accounting requires appropriate compensating operations.

Deleting the purchase record must not erase its financial history.

### 60\. Supplier disputes

```text
src/disputes/
├── mod.rs
├── dispute_reference.rs
├── disputed_purchase.rs
├── disputed_invoice.rs
├── disputed_quantity.rs
├── disputed_price.rs
├── disputed_quality.rs
├── evidence_package.rs
├── resolution_reference.rs
├── adjustment_reference.rs
└── reconciliation.rs
```

Contracts owns contractual dispute administration and remedies.

Purchases owns the acquisition facts and discrepancies supporting the dispute.

### Part XVI — Inventory and asset integration

### 61\. Inventory integration

```text
src/inventory_integration/
├── mod.rs
├── inventory_item_reference.rs
├── goods_receipt_request.rs
├── goods_receipt_confirmation.rs
├── goods_in_transit_reference.rs
├── accepted_quantity_evidence.rs
├── rejected_quantity_evidence.rs
├── lot_reference.rs
├── serial_reference.rs
├── quarantine_reference.rs
├── purchase_return_request.rs
├── purchase_return_confirmation.rs
├── inventory_adjustment_reference.rs
└── reconciliation.rs
```

Purchases must not maintain its own stock balance.

A goods purchase may be commercially confirmed while Inventory receipt remains pending.

### 62\. Assets integration

```text
src/assets_integration/
├── mod.rs
├── asset_candidate.rs
├── acquisition_evidence.rs
├── cost_component_evidence.rs
├── asset_registration_request.rs
├── asset_registration_confirmation.rs
├── construction_in_progress_reference.rs
├── commissioning_reference.rs
├── asset_adjustment_reference.rs
└── reconciliation.rs
```

Assets and Accounting shall determine asset classification and recognition.

### 63\. Procurement integration

```text
src/procurement_integration/
├── mod.rs
├── requisition_reference.rs
├── purchase_order_reference.rs
├── order_line_reference.rs
├── approved_terms_evidence.rs
├── acquisition_progress.rs
├── commitment_consumption_request.rs
├── commitment_release_request.rs
├── supplier_fulfilment_evidence.rs
├── amendment_reference.rs
└── reconciliation.rs
```

The Procurement design shall be revised to delegate executed acquisition records to Purchases.

It must not maintain an independent authoritative copy of the same purchase transaction.

### Part XVII — Costing, taxation and currency

### 64\. Costing integration

```text
src/costing_integration/
├── mod.rs
├── purchase_cost_object.rs
├── acquisition_cost_evidence.rs
├── supplementary_cost_evidence.rs
├── freight_cost_reference.rs
├── import_cost_reference.rs
├── allocation_driver_evidence.rs
├── landed_cost_request.rs
├── cost_centre_reference.rs
├── project_cost_reference.rs
├── purchase_variance_reference.rs
└── reconciliation.rs
```

Costing shall determine appropriate allocations and purchase-related cost measurements.

### 65\. Taxation integration

```text
src/taxation_integration/
├── mod.rs
├── tax_context.rs
├── jurisdiction_reference.rs
├── tax_classification_reference.rs
├── tax_invoice_evidence.rs
├── recoverable_tax_reference.rs
├── non_recoverable_tax_reference.rs
├── withholding_tax_reference.rs
├── reverse_charge_reference.rs
├── import_tax_reference.rs
├── tax_adjustment_reference.rs
└── reconciliation.rs
```

Purchases shall support applicable tax arrangements through authoritative tax determinations.

It must not hardcode tax rates, exemptions, recoverability percentages or jurisdiction-specific tax treatments.

### 66\. Currency integration

```text
src/currency_integration/
├── mod.rs
├── document_currency_reference.rs
├── book_currency_reference.rs
├── settlement_currency_reference.rs
├── exchange_rate_reference.rs
├── rate_source_evidence.rs
├── conversion_reference.rs
├── exchange_difference_reference.rs
└── reconciliation.rs
```

Purchase document currency, Book currency and settlement currency may differ.

Original currency amounts shall be preserved alongside authorised conversion references.

### Part XVIII — Budgeting, Payables and settlement

### 67\. Budgeting integration

```text
src/budgeting_integration/
├── mod.rs
├── budget_reference.rs
├── appropriation_reference.rs
├── availability_evidence.rs
├── commitment_reference.rs
├── expenditure_request.rs
├── commitment_consumption.rs
├── commitment_release.rs
├── budget_exception_reference.rs
└── reconciliation.rs
```

Budgeting shall remain the sole authority for budget availability, commitments and expenditure controls.

Purchases shall not independently deduct purchase amounts from a stored budget balance.

### 68\. Payables integration

```text
src/payables_integration/
├── mod.rs
├── creditor_reference.rs
├── vendor_bill_reference.rs
├── liability_recognition_evidence.rs
├── liability_reference.rs
├── due_date_reference.rs
├── settlement_allocation_reference.rs
├── outstanding_amount_reference.rs
├── supplier_credit_reference.rs
├── advance_application_reference.rs
├── liability_adjustment_reference.rs
└── reconciliation.rs
```

The existing Payables implementation must be strengthened to provide authoritative creditor information.

The Purchases crate shall not maintain a separate purchases ledger or creditor running balance.

### 69\. Settlement integration

```text
src/settlement_integration/
├── mod.rs
├── settlement_observation.rs
├── settlement_reference.rs
├── cashbook_reference.rs
├── bank_transaction_reference.rs
├── settlement_method_reference.rs
├── partial_settlement_reference.rs
├── advance_settlement_reference.rs
├── refund_reference.rs
├── settlement_confirmation.rs
└── reconciliation.rs
```

Purchases records or references settlement evidence. It does not move funds.

### Part XIX — Accounting integration

### 70\. Financial recognition interface

```text
src/accounting_integration/
├── mod.rs
├── acquisition_facts.rs
├── recognition_request.rs
├── inventory_recognition_reference.rs
├── expense_recognition_reference.rs
├── asset_recognition_reference.rs
├── prepayment_reference.rs
├── accrual_reference.rs
├── goods_received_not_invoiced_reference.rs
├── invoice_received_not_acquired_reference.rs
├── liability_reference.rs
├── tax_reference.rs
├── settlement_reference.rs
├── adjustment_reference.rs
├── reversal_reference.rs
├── commitment_receipt.rs
├── financial_status.rs
└── reconciliation.rs
```

Purchases shall provide complete acquisition facts to Accounting.

It must not independently determine debit and credit accounts, post journal entries or implement another posting validation engine.

### 71\. Acquisition recognition scenarios

| Scenario                             | Potential accounting treatment                             |
| ------------------------------------ | ---------------------------------------------------------- |
| Merchandise acquired for resale      | Inventory recognition                                      |
| Office supplies consumed immediately | Expense recognition                                        |
| Equipment acquired for long-term use | Asset recognition where criteria are satisfied             |
| Supplier paid before acquisition     | Advance or prepayment                                      |
| Goods received before invoice        | Inventory or expense with an applicable accrued obligation |
| Invoice received before goods        | Assessment of contractual rights and obligations           |
| Services consumed before invoice     | Accrued expense where applicable                           |
| Purchase returned                    | Adjustment of the original recognition                     |
| Recoverable purchase tax             | Recoverable tax balance                                    |
| Non-recoverable acquisition tax      | Applicable asset cost or expense                           |

These are illustrative accounting possibilities, not hardcoded rules for Purchases.

### 72\. Illustrative credit purchase

Assume merchandise costing $1,000 is acquired on credit, with $150 of recoverable tax.

Illustrative supplier invoice

### $1,150.00

Merchandise

$1,000.00

Recoverable tax

$150.00

### Illustrative accounting outcome

| Account         | Debit  | Credit |
| --------------- | ------ | ------ |
| Inventory       | $1,000 | —      |
| Recoverable tax | $150   | —      |
| Trade payables  | —      | $1,150 |
| Total           | $1,150 | $1,150 |

Assumes inventory recognition criteria are satisfied, a perpetual inventory approach applies and the tax is fully recoverable. Accounting determines the actual treatment.

### 73\. Continuous financial processing

1

User records purchase

2

Purchases validates acquisition evidence

3

Application coordinates applicable domain operations

4

Inventory or Assets confirms resource effects

5

Taxation and Costing supply authoritative determinations

6

Accounting determines recognition

7

Ledger Core validates and commits the posting through approved persistence

8

Reporting exposes the recognised financial outcome

Users shall be able to view recognised purchase expenses, inventory acquisitions, asset additions, outstanding supplier liabilities and cash movements continuously.

Financial statements shall not require month-end closing merely to display transactions already recognised and committed.

### Part XX — Environmental integration

### 74\. Sustainable purchasing

```text
src/environmental_integration/
├── mod.rs
├── purchased_resource_evidence.rs
├── supplier_environmental_reference.rs
├── resource_origin_evidence.rs
├── packaging_evidence.rs
├── recycled_content_reference.rs
├── certification_reference.rs
├── purchased_emissions_input.rs
├── lifecycle_assessment_reference.rs
└── reconciliation.rs
```

Environmental shall own emissions accounting and environmental measurement methodologies.

Purchases shall supply acquisition quantities, supplier evidence and relevant resource characteristics.

### Part XXI — Controls, approvals and lifecycle

### 75\. Purchasing controls

```text
src/controls/
├── mod.rs
├── control_definition.rs
├── authority_requirements.rs
├── duplicate_purchase_control.rs
├── duplicate_invoice_control.rs
├── unauthorised_purchase_control.rs
├── price_variance_control.rs
├── quantity_variance_control.rs
├── budget_control_reference.rs
├── related_party_control.rs
├── supplier_change_control.rs
├── split_purchase_detection.rs
├── missing_document_control.rs
├── segregation_of_duties.rs
└── validation.rs
```

Controls shall be configurable and proportionate to the user's Book and organisation.

An individual recording groceries must not be forced through the same approval structure as a government purchasing department.

### 76\. Approvals

```text
src/approvals/
├── mod.rs
├── approval_requirement.rs
├── purchase_approval.rs
├── invoice_approval.rs
├── matching_exception_approval.rs
├── adjustment_approval.rs
├── return_approval.rs
├── cancellation_approval.rs
├── approval_revision.rs
├── approval_evidence.rs
└── validation.rs
```

Workflow owns general-purpose workflow execution.

Purchases owns the conditions under which acquisition-specific approval is required.

An approval must bind to the exact purchase revision and applicable policy.

### 77\. Lifecycle management

```text
src/lifecycle/
├── mod.rs
├── purchase_lifecycle.rs
├── invoice_lifecycle.rs
├── receipt_lifecycle.rs
├── matching_lifecycle.rs
├── acceptance_lifecycle.rs
├── adjustment_lifecycle.rs
├── return_lifecycle.rs
├── transition.rs
├── transition_guard.rs
└── validation.rs
```

### 77.1 Purchase lifecycle

1

Draft

2

Evidence captured

3

Validated

4

Matched where required

5

Approved where required

6

Acquisition confirmed

7

Financially processed where applicable

8

Reconciled

9

Closed

Alternative controlled states include disputed, held, partially received, partially accepted, cancelled and recovery required.

This is a representative lifecycle, not a mandatory sequence for every purchase.

### 77.2 Independent status dimensions

| Dimension      | Example                 |
| -------------- | ----------------------- |
| Acquisition    | Confirmed               |
| Receipt        | Partially received      |
| Inspection     | Pending                 |
| Matching       | Discrepant              |
| Approval       | Approved exception      |
| Inventory      | Receipt committed       |
| Payables       | Liability recognised    |
| Settlement     | Partially settled       |
| Accounting     | Posted                  |
| Reconciliation | Outstanding discrepancy |

One overloaded purchase status must not conceal these distinct outcomes.

### Part XXII — Evidence and reconciliation

### 78\. Evidence management

```text
src/evidence/
├── mod.rs
├── evidence_reference.rs
├── acquisition_evidence.rs
├── supplier_evidence.rs
├── document_evidence.rs
├── quantity_evidence.rs
├── price_evidence.rs
├── receipt_evidence.rs
├── acceptance_evidence.rs
├── matching_evidence.rs
├── approval_evidence.rs
├── settlement_evidence.rs
├── correction_evidence.rs
├── provenance.rs
├── integrity_reference.rs
└── verification.rs
```

Every authoritative purchase must preserve sufficient evidence to explain who recorded it, what was acquired, when it occurred, the applicable terms, quantities, amounts, policies, approvals and resulting authority receipts.

### 79\. Purchase reconciliation

```text
src/reconciliation/
├── mod.rs
├── purchase_reconciliation.rs
├── order_reconciliation.rs
├── supplier_invoice_reconciliation.rs
├── receipt_reconciliation.rs
├── quantity_reconciliation.rs
├── price_reconciliation.rs
├── discount_reconciliation.rs
├── tax_reconciliation.rs
├── inventory_reconciliation.rs
├── asset_reconciliation.rs
├── budget_reconciliation.rs
├── payable_reconciliation.rs
├── settlement_reconciliation.rs
├── accounting_reconciliation.rs
├── return_reconciliation.rs
├── discrepancy.rs
├── resolution.rs
└── verification.rs
```

Purchase reconciliation shall establish agreement between acquisition records and the applicable authoritative services.

Ledger Services remains responsible for ledger-level and control-account reconciliation.

Purchases must not independently calculate a competing financial truth.

### Part XXIII — Integration architecture

### 80\. Integration contracts

```text
src/integration/
├── mod.rs
├── contracts/
│   ├── mod.rs
│   ├── procurement.rs
│   ├── inventory.rs
│   ├── catalogue.rs
│   ├── assets.rs
│   ├── contracts.rs
│   ├── logistics.rs
│   ├── costing.rs
│   ├── taxation.rs
│   ├── budgeting.rs
│   ├── payables.rs
│   ├── accounting.rs
│   ├── treasury.rs
│   ├── workflow.rs
│   └── multimodal.rs
├── requests.rs
├── responses.rs
├── operation_identity.rs
├── authority_receipts.rs
├── failure_semantics.rs
├── compatibility.rs
└── validation.rs
```

These modules shall contain purchase-facing integration requirements and validated evidence contracts.

They shall not import or reproduce sibling domain implementations.

### 81\. Proposed Cargo manifest

Following the naming convention verified in the existing Payables design:

```toml
[package]
name = "vimbai_service_purchases"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json.workspace = true
```

The final dependency set shall be reconciled with the actual workspace manifest and approved architecture.

The crate root shall enforce:

```rust
#![forbid(unsafe_code)]
```

This proposed manifest has not been compiled.

### Part XXIV — Persistence and query infrastructure

### 82\. Persistence

```text
src/persistence/
├── mod.rs
├── repositories/
│   ├── mod.rs
│   ├── purchases.rs
│   ├── purchase_lines.rs
│   ├── receipts.rs
│   ├── supplier_invoice_evidence.rs
│   ├── matching_records.rs
│   ├── acceptance_records.rs
│   ├── adjustments.rs
│   ├── returns.rs
│   └── reconciliation.rs
├── transaction_requirements.rs
├── revision_control.rs
├── idempotency_records.rs
├── operation_state.rs
├── pagination.rs
├── snapshot_reference.rs
└── consistency.rs
```

Purchases shall define business persistence requirements.

Database adapters shall own SQLite and PostgreSQL storage implementations, transactions, isolation and durable persistence.

### 83\. Queries

```text
src/queries/
├── mod.rs
├── purchases.rs
├── purchase_history.rs
├── purchases_by_supplier.rs
├── purchases_by_resource.rs
├── purchases_by_period.rs
├── purchases_by_currency.rs
├── purchases_by_department.rs
├── purchase_receipts.rs
├── unmatched_invoices.rs
├── pending_acceptance.rs
├── purchase_returns.rs
├── discrepancies.rs
├── reconciliation_status.rs
└── pagination.rs
```

Queries shall support consistent snapshots, cursor pagination, streaming and authorised historical access.

A fixed 2,000-record retrieval limit such as the one currently present in the Payables purchases ledger must not become a universal purchasing limitation.

### 84\. Projections

```text
src/projections/
├── mod.rs
├── purchase_dashboard.rs
├── acquisition_overview.rs
├── supplier_purchase_overview.rs
├── purchase_category_overview.rs
├── purchase_matching_overview.rs
├── purchase_return_overview.rs
├── outstanding_evidence.rs
├── discrepancy_overview.rs
├── financial_reference_overview.rs
└── rebuild.rs
```

All projections must be reconstructable.

Cached purchase totals must not become independent financial balances.

### Part XXV — Purchasing analytics and intelligence

### 85\. Purchase analytics

```text
src/analytics/
├── mod.rs
├── metric_definitions.rs
├── metric_evidence.rs
├── purchase_volume.rs
├── purchase_frequency.rs
├── purchase_price_variance.rs
├── supplier_concentration.rs
├── category_expenditure.rs
├── matching_performance.rs
├── return_frequency.rs
├── acquisition_lead_time.rs
├── discount_utilisation.rs
├── rebate_eligibility_evidence.rs
└── verification.rs
```

Purchases shall provide domain-specific metric definitions and evidence.

Analytics and Reporting shall own general analytical execution and report generation.

### 86\. Purchase price variance example

### Purchase price variance

Expected unit price

### $20

Actual unit price

### $23

Quantity acquired

### 100

Expected cost

### $2,000

Actual cost

### $2,300

Price variance

### $300 Unfavourable

Illustrative calculation. Production variance determination belongs to the approved Costing and calculation authorities.

### 87\. Purchasing intelligence

```text
src/intelligence/
├── mod.rs
├── duplicate_purchase_signals.rs
├── duplicate_invoice_signals.rs
├── abnormal_price_signals.rs
├── unusual_quantity_signals.rs
├── missing_receipt_signals.rs
├── supplier_concentration_signals.rs
├── recurring_purchase_signals.rs
├── split_purchase_signals.rs
├── discount_opportunity_signals.rs
├── rebate_opportunity_signals.rs
├── unusual_return_signals.rs
├── recommendation_context.rs
├── recommendation_validation.rs
└── explanation.rs
```

Purchases shall support deterministic intelligence without requiring artificial intelligence.

For example, it should identify duplicate supplier invoices, unexpected price increases, missed contractual discounts, unusual acquisition patterns and purchases potentially split to avoid approval thresholds.

Platform Intelligence shall provide the general intelligence infrastructure.

Recommendations must not automatically become approved purchases.

### Part XXVI — Events

### 88\. Purchase domain events

```text
src/events/
├── mod.rs
├── definitions.rs
├── envelope_reference.rs
├── purchase_events.rs
├── receipt_events.rs
├── invoice_events.rs
├── matching_events.rs
├── acceptance_events.rs
├── adjustment_events.rs
├── return_events.rs
├── discrepancy_events.rs
├── reconciliation_events.rs
├── event_version.rs
└── validation.rs
```

Proposed event names include:

```text
purchases.purchase.created
purchases.purchase.validated
purchases.purchase.confirmed
purchases.purchase.approved
purchases.receipt.recorded
purchases.invoice.received
purchases.invoice.duplicate_detected
purchases.matching.completed
purchases.matching.discrepancy_detected
purchases.acceptance.confirmed
purchases.acceptance.partially_confirmed
purchases.adjustment.requested
purchases.adjustment.confirmed
purchases.return.requested
purchases.return.completed
purchases.purchase.cancelled
purchases.purchase.reconciled
purchases.purchase.closed
```

Platform Events owns delivery infrastructure.

Consumers shall tolerate duplicate, delayed and supported out-of-order events without duplicating purchase effects.

### Part XXVII — Offline-first operation

### 89\. Offline purchases

```text
src/offline/
├── mod.rs
├── capabilities.rs
├── local_authority.rs
├── delegated_authority.rs
├── cached_supplier_references.rs
├── cached_catalogue_references.rs
├── cached_purchase_orders.rs
├── offline_purchase_capture.rs
├── offline_receipt_capture.rs
├── offline_invoice_capture.rs
├── offline_matching.rs
├── offline_approval_evidence.rs
├── pending_operations.rs
├── restrictions.rs
├── expiry.rs
└── validation.rs
```

A person must be able to record ordinary purchases without internet access.

| Operation                           | Offline treatment                            |
| ----------------------------------- | -------------------------------------------- |
| Record grocery purchase             | Permitted under local authority              |
| Photograph receipt                  | Permitted                                    |
| Record supplier invoice             | Permitted as acquisition evidence            |
| Confirm local acquisition           | Requires valid local authority               |
| Allocate centrally controlled stock | Requires appropriate delegated authority     |
| Approve corporate expenditure       | Requires valid approval authority            |
| Confirm remote supplier liability   | Requires authoritative receipt               |
| Confirm local financial posting     | Permitted if the local Book is authoritative |
| Confirm remote financial posting    | Requires remote commitment evidence          |

Offline operation shall not mean merely displaying previously cached information.

A locally authoritative Book shall be capable of completing permitted acquisition and financial operations without a central server.

### 90\. Synchronisation

```text
src/synchronisation/
├── mod.rs
├── operation_exchange.rs
├── purchase_revision_exchange.rs
├── document_evidence_exchange.rs
├── receipt_exchange.rs
├── matching_exchange.rs
├── adjustment_exchange.rs
├── return_exchange.rs
├── dependency_tracking.rs
├── conflict_classification.rs
├── conflict_resolution.rs
├── duplicate_confirmation.rs
└── verification.rs
```

Existing offline synchronisation infrastructure shall handle replication and exchange.

Purchases defines acquisition-specific conflict semantics.

Last-write-wins must not silently resolve conflicting purchase quantities, invoice allocations, approvals or financial commitment references.

### Part XXVIII — Concurrency and distributed operation

### 91\. Concurrency

```text
src/concurrency/
├── mod.rs
├── aggregate_revision.rs
├── optimistic_control.rs
├── operation_preconditions.rs
├── purchase_claims.rs
├── invoice_identity_claims.rs
├── receipt_allocation_claims.rs
├── matching_claims.rs
├── return_quantity_claims.rs
├── concurrent_adjustment.rs
├── conflict_detection.rs
└── validation.rs
```

Concurrency guarantees shall prevent duplicate purchases, double allocation of receipts, duplicate supplier invoice acceptance, conflicting approvals and excessive returns.

### Example

Two employees attempt to record the same supplier invoice simultaneously.

The system shall enforce the appropriate scoped document identity atomically. A preliminary duplicate lookup alone is insufficient because both employees could pass the lookup before either transaction commits.

The existing database authority shall enforce the required transactional uniqueness.

### 92\. Distributed purchases

```text
src/distributed/
├── mod.rs
├── facility_partition.rs
├── organisation_partition.rs
├── purchase_partition.rs
├── authority_assignment.rs
├── remote_operation.rs
├── cross_facility_coordination.rs
├── coordination_state.rs
├── partial_failure.rs
└── reconciliation.rs
```

Large organisations shall be able to process purchases independently across facilities and regions.

Failure in one organisation or facility must not disable unrelated purchasing operations.

### 93\. Federated purchasing

```text
src/federation/
├── mod.rs
├── participant_reference.rs
├── federation_agreement_reference.rs
├── shared_purchase_reference.rs
├── shared_invoice_evidence.rs
├── shared_receipt_evidence.rs
├── reciprocal_transaction_reference.rs
├── external_authority.rs
├── trust_evidence.rs
├── disclosure_policy.rs
└── reconciliation.rs
```

### Supplier

Independent Book

Sales and receivables

### Buyer

Independent Book

Purchases and payables

Authorised evidence exchange

Invoice references · Delivery evidence · Acknowledgements · Corrections

Each participant retains independent financial authority, data ownership and access controls.

A supplier's sale and a buyer's purchase may refer to the same commercial exchange while remaining independent records in their respective Books.

### Part XXIX — Resilience and recovery

### 94\. Resilience

```text
src/resilience/
├── mod.rs
├── failure_classification.rs
├── document_failure.rs
├── inventory_failure.rs
├── payable_failure.rs
├── accounting_failure.rs
├── connectivity_failure.rs
├── power_interruption.rs
├── incomplete_operation.rs
├── degraded_operation.rs
├── retry_eligibility.rs
├── isolation.rs
└── continuity.rs
```

Purchases shall distinguish confirmed failure from an unknown outcome.

Unknown outcomes must be reconciled before potentially duplicative retries.

### 95\. Recovery

```text
src/recovery/
├── mod.rs
├── interrupted_purchase.rs
├── interrupted_receipt.rs
├── interrupted_matching.rs
├── interrupted_adjustment.rs
├── missing_inventory_receipt.rs
├── missing_payable_receipt.rs
├── missing_financial_receipt.rs
├── orphaned_operation.rs
├── compensation_request.rs
├── replay_validation.rs
├── reconciliation_recovery.rs
├── projection_rebuild.rs
└── recovery_verification.rs
```

### Recovery scenario

A purchase is recorded and Accounting successfully commits the financial entry, but the application loses power before Purchases receives the commitment confirmation.

On restart, Purchases must recover the original operation identity, query the authoritative financial outcome, recover the commitment receipt and complete reconciliation.

It must not submit another financial posting simply because its local status remains pending.

Cross-authority operations shall use durable coordination state and idempotent requests. Where a shared atomic transaction is unavailable, the system must not claim distributed atomicity.

### Part XXX — Security, privacy and compliance

### 96\. Purchasing security

```text
src/security/
├── mod.rs
├── operation_permissions.rs
├── authority_requirements.rs
├── purchase_access.rs
├── supplier_information_access.rs
├── document_access.rs
├── invoice_approval_control.rs
├── adjustment_control.rs
├── return_control.rs
├── segregation_of_duties.rs
├── external_evidence_validation.rs
├── replay_protection_requirements.rs
└── security_evidence.rs
```

Purchases shall define business-specific security requirements.

Identity, RBAC, ABAC and Security shall supply authoritative access decisions.

### 97\. Privacy

```text
src/privacy/
├── mod.rs
├── classification_reference.rs
├── supplier_information.rs
├── purchaser_information.rs
├── employee_information.rs
├── commercial_confidentiality.rs
├── price_confidentiality.rs
├── selective_disclosure.rs
├── retention_reference.rs
├── redaction_requirements.rs
└── export_validation.rs
```

Purchase history, supplier prices and contractual discounts may contain commercially sensitive information.

Access shall be scoped and auditable.

### 98\. Compliance

```text
src/compliance/
├── mod.rs
├── jurisdiction_reference.rs
├── requirement_reference.rs
├── supplier_qualification_reference.rs
├── invoice_requirement_reference.rs
├── public_procurement_reference.rs
├── related_party_reference.rs
├── restricted_resource_reference.rs
├── documentation_requirements.rs
├── retention_requirements.rs
└── compliance_evidence.rs
```

Compliance owns regulatory requirements and assessments.

Purchases shall apply relevant acquisition-specific requirements and preserve the supporting evidence.

### Part XXXI — Interoperability and migration

### 99\. Interoperability

```text
src/interoperability/
├── mod.rs
├── purchase_mapping.rs
├── purchase_line_mapping.rs
├── supplier_mapping.rs
├── invoice_mapping.rs
├── receipt_mapping.rs
├── debit_note_mapping.rs
├── credit_note_mapping.rs
├── return_mapping.rs
├── unit_mapping.rs
├── currency_mapping.rs
├── compatibility.rs
└── validation.rs
```

Potential interoperability targets include:

| Standard or format | Purpose                               |
| ------------------ | ------------------------------------- |
| UBL                | Structured purchase documents         |
| Peppol             | Electronic business document exchange |
| UN/EDIFACT         | Commercial data exchange              |
| ANSI X12           | Electronic purchasing documents       |
| GS1                | Product identification                |
| UN/CEFACT          | Trade and commercial semantics        |
| CSV                | Purchase data import and export       |
| XLSX               | Spreadsheet migration                 |
| JSON               | Structured application exchange       |
| XML                | Structured commercial documents       |
| PDF                | Supporting document references        |
| OpenAPI            | Published service contracts           |

These are proposed interoperability targets, not claims of implemented support.

Platform Integrations shall own external protocol connectivity.

### 100\. Migration

```text
src/migration/
├── mod.rs
├── source_mapping.rs
├── legacy_purchase_mapping.rs
├── legacy_invoice_mapping.rs
├── legacy_receipt_mapping.rs
├── legacy_supplier_mapping.rs
├── legacy_adjustment_mapping.rs
├── legacy_return_mapping.rs
├── accounting_document_mapping.rs
├── creditor_transaction_reference_mapping.rs
├── duplicate_detection.rs
├── historical_identity_mapping.rs
├── migration_validation.rs
└── reconciliation.rs
```

### 100.1 Existing Vimbai migration requirements

The migration must account for:

```text
CREDITOR_TRANSACTION
PURCHASES_JOURNAL
PURCHASES_RETURNS_JOURNAL
VENDOR_BILL
EXPENSE
EXPENSES_JOURNAL
```

These existing record types must not be copied indiscriminately into a new purchase database.

One historical purchase may already be represented by a vendor bill, a creditor transaction, an accounting journal and a settlement record.

Migration shall identify and link these representations without treating them as four independent purchases.

### 100.2 External migration

Purchases shall support migration from paper purchase books, handwritten receipts, spreadsheets, existing accounting software, ERP systems and electronic supplier invoices.

Multimodal owns extraction. Data owns migration pipelines. Purchases owns acquisition-specific validation and reconciliation.

### Part XXXII — Diagnostics, performance and verification

### 101\. Diagnostics

```text
src/diagnostics/
├── mod.rs
├── health.rs
├── purchase_health.rs
├── matching_health.rs
├── document_health.rs
├── integration_health.rs
├── reconciliation_health.rs
├── pending_operation_health.rs
├── resource_usage.rs
└── diagnostic_report.rs
```

### 102\. Performance

```text
src/performance/
├── mod.rs
├── resource_requirements.rs
├── query_requirements.rs
├── bulk_purchase_requirements.rs
├── matching_workload.rs
├── document_workload.rs
├── reconciliation_workload.rs
├── streaming_requirements.rs
├── backpressure_requirements.rs
└── performance_evidence.rs
```

Purchases shall scale from one transaction on an offline smartphone to high-volume enterprise acquisition processing.

Runtime and Database shall supply execution and storage optimisation.

No arbitrary business ceiling shall limit the number of purchases, suppliers, purchase lines, documents or organisations.

Configurable resource protection remains mandatory.

### 103\. Independent verification

```text
src/verification/
├── mod.rs
├── invariant_verification.rs
├── purchase_verification.rs
├── quantity_verification.rs
├── document_verification.rs
├── matching_verification.rs
├── acceptance_verification.rs
├── adjustment_verification.rs
├── return_verification.rs
├── inventory_reference_verification.rs
├── payable_reference_verification.rs
├── financial_reference_verification.rs
├── recovery_verification.rs
└── independent_verification.rs
```

Independent verification shall reconstruct purchase history, verify document relationships, reconcile acquisition quantities and confirm agreement with the applicable authoritative financial records.

### Part XXXIII — Core domain model

### 104\. Proposed primary types

```text
PurchaseId
PurchaseReference
PurchaseContext
Purchase
PurchaseLine
PurchaseRevision
PurchaseSource
AcquisitionEvidence
SupplierReference
SupplierSnapshot
PurchaseTermsSnapshot
PurchaseReceipt
ReceivedSupplierInvoice
PurchaseMatch
MatchingRequirement
MatchingResult
PurchaseDiscrepancy
AcquisitionAcceptance
PurchaseAdjustment
PurchaseReturn
SupplierCreditNoteReference
PurchaseApprovalEvidence
PurchaseOperation
AuthorityReceipt
PurchaseReconciliation
```

### 105\. Illustrative purchase aggregate

```rust
pub struct Purchase {
    pub id: PurchaseId,
    pub book: BookReference,
    pub organisation: Option<OrganisationReference>,
    pub supplier: SupplierReference,
    pub source: PurchaseSource,
    pub document_currency: CurrencyReference,
    pub terms: TermsSnapshotReference,
    pub acquisition_status: AcquisitionStatus,
    pub receipt_status: ReceiptStatus,
    pub matching_status: MatchingStatus,
    pub approval_status: ApprovalStatus,
    pub financial_status: FinancialStatus,
    pub reconciliation_status: ReconciliationStatus,
    pub revision: Revision,
}
```

This is a conceptual model, not compiled repository code.

Large purchase-line collections shall support paginated or streamed relationships rather than requiring the complete acquisition history to be loaded into memory.

### 106\. Numerical correctness

Purchases shall preserve:

| Numerical concept | Required treatment                          |
| ----------------- | ------------------------------------------- |
| Monetary amount   | Authoritative exact Money representation    |
| Quantity          | Validated quantity and unit                 |
| Unit price        | Exact decimal representation                |
| Currency          | Validated currency reference                |
| Exchange rate     | Authoritative rate evidence                 |
| Discount          | Applicable commercial terms and calculation |
| Tax               | Authoritative tax determination             |
| Rounding          | Explicit applicable policy                  |
| Missing amount    | Unknown or invalid, never silently zero     |

The six-decimal financial wire convention must not become a universal internal precision limit.

Floating-point arithmetic shall not determine authoritative monetary amounts.

### Part XXXIV — Configuration and documentation

### 107\. Configuration structure

```text
config/
├── profiles/
│   ├── personal/
│   ├── household/
│   ├── commercial/
│   ├── industrial/
│   └── public_sector/
├── policies/
│   ├── direct_purchases/
│   ├── documentation/
│   ├── matching/
│   ├── acceptance/
│   ├── adjustments/
│   ├── returns/
│   ├── approvals/
│   └── offline/
├── classifications/
├── matching_profiles/
├── evidence_requirements/
└── README.md
```

### 108\. Schema structure

```text
schemas/
├── purchases/
├── purchase_lines/
├── receipts/
├── supplier_invoice_evidence/
├── matching/
├── acceptance/
├── discrepancies/
├── adjustments/
├── returns/
├── reconciliation/
├── configuration/
└── events/
```

Public API contracts shall remain reconciled with the existing root contract infrastructure.

### 109\. Documentation structure

```text
docs/
├── architecture/
│   ├── overview.md
│   ├── authority-boundaries.md
│   ├── dependency-rules.md
│   ├── domain-model.md
│   ├── lifecycle-model.md
│   └── consistency-model.md
├── purchases/
│   ├── direct-purchases.md
│   ├── cash-purchases.md
│   ├── credit-purchases.md
│   ├── order-based-purchases.md
│   └── contract-based-purchases.md
├── documents/
│   ├── receipts.md
│   ├── supplier-invoices.md
│   └── document-capture.md
├── matching/
│   ├── two-way-matching.md
│   ├── three-way-matching.md
│   ├── four-way-matching.md
│   └── exception-management.md
├── corrections/
│   ├── adjustments.md
│   ├── returns.md
│   └── cancellations.md
├── integration/
│   ├── procurement.md
│   ├── inventory.md
│   ├── assets.md
│   ├── costing.md
│   ├── taxation.md
│   ├── budgeting.md
│   ├── payables.md
│   └── accounting.md
├── operations/
│   ├── offline.md
│   ├── concurrency.md
│   ├── distributed.md
│   ├── federation.md
│   └── recovery.md
├── security/
├── privacy/
├── compliance/
├── migration/
├── interoperability/
├── testing/
├── decisions/
└── components/
    └── README.md
```

Every implemented source file shall have corresponding engineering documentation covering its purpose, authority, dependencies, inputs, outputs, invariants, security implications, failure semantics and verification requirements.

### Part XXXV — User experience

### 110\. Personal and household purchases

The simplest purchasing interface should require only the information necessary to record a valid transaction.

### Record purchase

Illustrative

Purchase description

Groceries

Amount

### $24.50

Settlement

### Cash

Supplier

Local grocery shop

Receipt attached

Review purchase

Conceptual interface. No actual purchase is submitted.

An individual should not need to create a purchase requisition, supplier contract, purchase order and three-way matching record merely to record groceries.

### 111\. Enterprise purchasing workspace

### Purchases

Illustrative company workspace

Purchases this month

### $248,650

Purchase transactions

### 1,482

Unmatched invoices

### 23

Pending acceptance

### 16

### Purchase expenditure by category

Merchandise

45%

Raw materials

30%

Services

15%

Equipment

10%

Purchases

Invoices

Receipts

Matching

Returns

Discrepancies

Suppliers

Analysis

Reports

Synthetic data and proposed interface, not an existing application screenshot.

The interface shall adapt to the applicable Book and authorised capabilities without introducing separate purchasing engines.

### Part XXXVI — Testing and engineering assurance

### 112\. Test structure

```text
tests/
├── unit/
│   ├── purchases/
│   ├── purchase_lines/
│   ├── receipts/
│   ├── matching/
│   ├── acceptance/
│   ├── adjustments/
│   └── returns/
├── property/
│   ├── quantity_conservation.rs
│   ├── matching_allocation.rs
│   ├── return_eligibility.rs
│   ├── purchase_lifecycle.rs
│   ├── deterministic_validation.rs
│   └── idempotency.rs
├── integration/
│   ├── procurement/
│   ├── inventory/
│   ├── assets/
│   ├── costing/
│   ├── taxation/
│   ├── budgeting/
│   ├── payables/
│   └── accounting/
├── concurrency/
├── offline/
├── synchronisation/
├── distributed/
├── federation/
├── recovery/
├── security/
├── migration/
├── compatibility/
├── performance/
└── conformance/
```

Cross-domain integration tests shall use the approved Application or integrity-suite architecture to avoid violating R5.

Nested test suites must be explicitly registered with the test harness.

### 113\. Benchmarks

```text
benches/
├── purchase_creation.rs
├── purchase_validation.rs
├── duplicate_detection.rs
├── bulk_purchase_processing.rs
├── invoice_matching.rs
├── receipt_allocation.rs
├── concurrent_purchases.rs
├── purchase_queries.rs
├── reconciliation.rs
└── large_purchase_history.rs
```

Benchmarks shall measure throughput, latency, memory consumption, storage consumption, recovery time and correctness under contention.

### 114\. Verification evidence

```text
verification/
├── requirements-matrix.md
├── invariants-matrix.md
├── ownership-matrix.md
├── integration-matrix.md
├── security-matrix.md
├── failure-matrix.md
├── migration-matrix.md
├── performance-matrix.md
└── readiness-assessment.md

evidence/
├── test-results/
├── conformance/
├── benchmarks/
├── security/
├── migration/
├── recovery/
└── release/
```

Verification evidence shall be reproducible and commit-specific.

### Part XXXVII — Mandatory purchase invariants

### 115\. Core invariants

| ID      | Mandatory invariant                                                      |
| ------- | ------------------------------------------------------------------------ |
| PUR-001 | Every purchase belongs to an authorised Book.                            |
| PUR-002 | Organisation isolation is enforced.                                      |
| PUR-003 | Purchase identities remain stable.                                       |
| PUR-004 | Purchase revisions remain traceable.                                     |
| PUR-005 | Acquisition records preserve original commercial evidence.               |
| PUR-006 | Purchase orders are not automatically treated as completed acquisitions. |
| PUR-007 | Supplier invoices are not automatically treated as receipt evidence.     |
| PUR-008 | Settlement does not automatically establish acquisition completion.      |
| PUR-009 | Physical receipt remains distinguishable from acceptance.                |
| PUR-010 | Acquisition quantities use valid measurement semantics.                  |
| PUR-011 | Monetary amounts use exact representations.                              |
| PUR-012 | Missing amounts do not silently become zero.                             |
| PUR-013 | Invalid currencies are rejected or explicitly unresolved.                |
| PUR-014 | Original document currency is preserved.                                 |
| PUR-015 | Exchange-rate evidence is traceable.                                     |
| PUR-016 | Duplicate invoices cannot duplicate financial effects.                   |
| PUR-017 | Duplicate purchase requests are idempotent.                              |
| PUR-018 | Matching allocations cannot consume the same receipt quantity twice.     |
| PUR-019 | Partial matching preserves unmatched quantities.                         |
| PUR-020 | Matching exceptions require applicable authority.                        |
| PUR-021 | Historical discrepancies remain visible.                                 |
| PUR-022 | Approval binds to the applicable purchase revision.                      |
| PUR-023 | Invalid lifecycle transitions are rejected.                              |
| PUR-024 | Returns reference the original acquisition.                              |
| PUR-025 | Return quantities cannot exceed eligible acquired quantities.            |
| PUR-026 | Credit notes cannot duplicate existing adjustments.                      |
| PUR-027 | Corrections preserve original evidence.                                  |
| PUR-028 | Cancellation cannot erase committed financial history.                   |
| PUR-029 | Purchase advances are not automatically expenses.                        |
| PUR-030 | Deposits preserve their applicable contractual classification.           |
| PUR-031 | Retentions reference authoritative contractual obligations.              |
| PUR-032 | Procurement remains authoritative for sourcing and orders.               |
| PUR-033 | Inventory remains authoritative for physical stock.                      |
| PUR-034 | Assets remains authoritative for asset records.                          |
| PUR-035 | Costing remains authoritative for cost allocation.                       |
| PUR-036 | Taxation remains authoritative for tax determination.                    |
| PUR-037 | Budgeting remains authoritative for budget availability.                 |
| PUR-038 | Payables remains authoritative for creditor obligations.                 |
| PUR-039 | Purchases does not maintain competing creditor balances.                 |
| PUR-040 | Accounting remains authoritative for financial recognition.              |
| PUR-041 | Ledger Core remains the sole posting integrity authority.                |
| PUR-042 | Purchases does not independently create journal entries.                 |
| PUR-043 | Unknown financial outcomes remain distinguishable.                       |
| PUR-044 | Recovery cannot duplicate committed effects.                             |
| PUR-045 | Concurrent operations detect conflicting revisions.                      |
| PUR-046 | Invoice uniqueness is enforced transactionally.                          |
| PUR-047 | Offline operations respect delegated authority.                          |
| PUR-048 | Synchronisation cannot silently overwrite confirmed history.             |
| PUR-049 | Federated participants retain independent authority.                     |
| PUR-050 | External evidence requires validation.                                   |
| PUR-051 | Historical policies remain reproducible.                                 |
| PUR-052 | Confidential purchase information requires authority.                    |
| PUR-053 | OCR output requires applicable validation.                               |
| PUR-054 | Recommendations do not automatically authorise acquisitions.             |
| PUR-055 | Projections remain reconstructable.                                      |
| PUR-056 | Queries cannot silently truncate authoritative results.                  |
| PUR-057 | No arbitrary business capacity ceilings are hardcoded.                   |
| PUR-058 | Resource protection limits are configurable.                             |
| PUR-059 | Unresolved discrepancies remain visible.                                 |
| PUR-060 | Independent verification is supported.                                   |
| PUR-061 | Migration cannot duplicate historical purchases.                         |
| PUR-062 | Purchase closure requires applicable reconciliation evidence.            |
| PUR-063 | Unrelated organisations remain operational during isolated failures.     |
| PUR-064 | Purchases does not duplicate sibling domain authorities.                 |

### Part XXXVIII — Implementation sequence

### 116\. Recommended implementation stages

| Stage | Deliverable                                        |
| ----- | -------------------------------------------------- |
| 1     | Repository governance reconciliation               |
| 2     | Procurement and Purchases authority reconciliation |
| 3     | Payables and Purchases authority reconciliation    |
| 4     | Existing Accounting purchase pathway audit         |
| 5     | Normative Purchases contract                       |
| 6     | Crate registration and foundations                 |
| 7     | Book-scoped context                                |
| 8     | Purchase policies and profiles                     |
| 9     | Core purchase records                              |
| 10    | Purchase lines                                     |
| 11    | Supplier references                                |
| 12    | Direct purchases                                   |
| 13    | Cash purchases                                     |
| 14    | Credit purchases                                   |
| 15    | Receipt capture                                    |
| 16    | Supplier invoice evidence                          |
| 17    | Duplicate detection                                |
| 18    | Inventory integration                              |
| 19    | Payables integration                               |
| 20    | Accounting integration                             |
| 21    | End-to-end reconciliation                          |
| 22    | Operational queries                                |
| 23    | Order-based purchases                              |
| 24    | Procurement integration                            |
| 25    | Contract-based purchases                           |
| 26    | Goods and services acquisitions                    |
| 27    | Asset acquisitions                                 |
| 28    | Works and intangible acquisitions                  |
| 29    | Purchase pricing evidence                          |
| 30    | Discounts and rebates                              |
| 31    | Supplementary charges                              |
| 32    | Two-way matching                                   |
| 33    | Three-way matching                                 |
| 34    | Four-way matching                                  |
| 35    | Partial matching                                   |
| 36    | Discrepancy management                             |
| 37    | Acceptance and inspections                         |
| 38    | Purchase advances                                  |
| 39    | Deposits and retentions                            |
| 40    | Instalment acquisitions                            |
| 41    | Purchase returns                                   |
| 42    | Debit and credit notes                             |
| 43    | Adjustments and cancellations                      |
| 44    | Costing integration                                |
| 45    | Taxation integration                               |
| 46    | Currency integration                               |
| 47    | Budgeting integration                              |
| 48    | International purchases                            |
| 49    | Intercompany purchases                             |
| 50    | Non-monetary acquisitions                          |
| 51    | Recurring and digital purchases                    |
| 52    | Environmental integration                          |
| 53    | Multimodal capture integration                     |
| 54    | Analytics and intelligence                         |
| 55    | Offline execution                                  |
| 56    | Synchronisation verification                       |
| 57    | Concurrency verification                           |
| 58    | Distributed purchasing                             |
| 59    | Federated purchasing                               |
| 60    | Resilience and recovery verification               |
| 61    | Security and privacy verification                  |
| 62    | Migration and interoperability                     |
| 63    | User interface integration                         |
| 64    | Cross-backend conformance                          |
| 65    | Performance and scale verification                 |
| 66    | Independent readiness assessment                   |

Security, transactional correctness, idempotency and recovery must be implemented from the first production-capable vertical slice, not deferred to the later verification stages.

### 117\. First end-to-end vertical slice

1

Record a direct purchase

2

Validate acquisition facts and authority

3

Identify the resource and supplier

4

Capture supporting receipt evidence

5

Confirm applicable inventory or expense effects

6

Determine tax and cost treatment

7

Recognise settlement or supplier liability

8

Process through Accounting

9

Commit through the approved ledger pathway

10

Recover authoritative commitment receipts

11

Reconcile and display the completed purchase

The first vertical slice shall support both immediate cash purchases and credit purchases.

Advanced procurement-linked purchasing must build on the same validated acquisition infrastructure.

### Part XXXIX — D4 readiness requirements

### 118\. Proposed acceptance gates

### Purchases readiness checklist

### 0/40

0% manually marked complete. This checklist does not execute repository tests.

Repository governance reconciled

Procurement ownership overlap resolved

Payables ownership overlap resolved

Existing Accounting pathways reconciled

Normative Purchases contract approved

Safe Rust enforced

Book isolation verified

Organisation isolation verified

Purchase domain types validated

Purchase lifecycle verified

Exact monetary handling verified

Physical quantity correctness verified

Duplicate invoice protection verified

Purchase idempotency verified

Receipt allocation verified

Matching correctness verified

Acceptance controls verified

Return eligibility verified

Adjustment correctness verified

Inventory integration verified

Assets integration verified

Procurement integration verified

Costing integration verified

Taxation integration verified

Budgeting integration verified

Payables integration verified

Accounting integration verified

Ledger commitment references verified

Continuous financial processing verified

Offline authority verified

Synchronisation conflicts verified

Concurrency verified

Distributed failure isolation verified

Federated authority verified

Crash recovery verified

Security and privacy verified

Cross-backend conformance verified

Migration correctness verified

Per-file documentation and performance evidence completed

Independent D4 assessment approved

Copy checklist

Reset

### Part XL — Final architectural specification

### 119\. Universal scalability

| Deployment        | Intended purchasing operation                             |
| ----------------- | --------------------------------------------------------- |
| Individual        | Ordinary daily purchases                                  |
| Household         | Household expenditure and acquisitions                    |
| Sole trader       | Merchandise and business supplies                         |
| Community         | Shared resource acquisitions                              |
| Small company     | Supplier invoices and stock purchases                     |
| Medium enterprise | Multiple departments and approval structures              |
| Large enterprise  | High-volume purchasing and matching                       |
| Multinational     | Distributed international acquisitions                    |
| Government        | Controlled public expenditure                             |
| Nonprofit         | Programme and restricted-fund acquisitions                |
| Federation        | Independent organisations exchanging acquisition evidence |

### 120\. Required architectural reconciliation

Before creating the independent Purchases crate, the following existing designs must be reconciled.

| Existing design | Required amendment                                                        |
| --------------- | ------------------------------------------------------------------------- |
| Procurement     | Delegate executed acquisition transaction ownership to Purchases          |
| Payables        | Preserve creditor accounting while referencing authoritative purchases    |
| Accounting      | Preserve financial journals while accepting verified acquisition facts    |
| Inventory       | Distinguish commercial acquisition from physical stock receipt            |
| Invoicing       | Establish received supplier document boundaries                           |
| Logistics       | Distinguish physical delivery from acquisition acceptance                 |
| Contracts       | Supply contractual terms without duplicating purchase administration      |
| Costing         | Supply acquisition cost calculations without duplicating purchase records |

This reconciliation is mandatory. Otherwise, creating another crate would contradict the requirement to avoid duplication.

### 121\. Final authority statement

Purchases owns what was acquired, from whom, under which commercial terms, in what quantity, supported by which evidence, and whether the acquisition has been correctly reconciled.

Procurement manages acquisition requirements and commitments.

Purchases records and administers executed acquisitions.

Inventory records physical stock movements.

Assets administers acquired assets.

Payables manages supplier obligations.

Costing determines costs.

Taxation determines applicable taxes.

Accounting determines financial recognition.

Ledger Core preserves posting integrity.

### 122\. Repository verification status

I inspected the complete 337-entry domain directory inventory, the complete dependency-rules document, relevant portions of four existing Rust source files and four neighbouring design documents, including additional sections of the Procurement design.

The Purchases directory does not currently exist.

The most significant verified architectural issue is the overlap between the proposed Purchases crate and the existing Procurement, Payables and Accounting responsibilities.

The most significant implementation issue identified is the inconsistency between stamped creditor balances and replayed balances for zero-movement transaction types in the existing purchases ledger.

A complete audit of all neighbouring design sections, workspace consumers, financial posting pathways and governance documents remains necessary before implementation approval.

The intended result is one universal purchasing infrastructure capable of handling acquisitions across every applicable Book, industry, currency, jurisdiction and deployment environment without duplicating Procurement, Payables, Accounting or Ledger Core.


## Separate acquisition receipt from asset commissioning and digital issuance

### Ownership

This file owns qualification of goods or digital acquisition evidence and its typed handoff requests.

### Does not own

This file does not own physical commissioning, capitalization, issuing digital licences or granting access.

### Invariants

Keep acquisition acceptance distinct from physical receipt and financial recognition. A request to register an asset or issue a digital entitlement carries original purchase line identity and expected evidence edition. Capture separate receipts from each owner: asset registered is not commissioned or capitalized, and commercial invoice is not a digital grant.

### Integration

~~~text
Qualified acquisition evidence and class-specific source terms
   ↓
Separate acquisition receipt from asset commissioning and digital issuance
   ↓
Assets, access-entitlement owner and Accounting intake
~~~

### Scalability

Process mixed physical and digital line classes in bounded pages and report unknown outcomes per line, not a batch-level success.

### Determinism

Pin line scope, immutable purchase edition, typed target owner and original handoff operation; wrong owner or revision cannot qualify.

### Resource safety

Check current scope and do not promote handoff or repeat unknown effects without owner reconciliation.

### Errors

AcquisitionEvidenceUnqualified, OwnerReceiptMissing, EvidenceEditionMismatch.

### Serialization

Purchase and line IDs, acquisition class, edition, scope, original handoff identity and separate owner dispositions.

### Testing

**Proposed; NotRun.** One delivery record and one supplier invoice prove neither commissioning nor digital access; after register receipt only the physical asset registration state changes.
