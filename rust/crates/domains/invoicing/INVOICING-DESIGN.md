**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI INVOICING

### Comprehensive invoicing, commercial billing and subscription management design specification

Target directory: `rust/crates/domains/invoicing/`

Package: `vimbai_service_invoicing`

Design target: D4 — implementation readiness.

Vimbai Invoicing shall become a comprehensive, secure, configurable, resilient and internationally applicable commercial invoicing infrastructure capable of serving individuals, sole traders, households, communities, companies, financial institutions, governments and international organisations.

It shall support everything from issuing a single invoice on an offline smartphone to processing billions of commercial billing records across distributed organisations.

The existing implementation shall be expanded rather than replaced with a separate V2 invoicing engine.

Invoicing must not duplicate Ledger Core, Accounting, Taxation, Inventory, Finance, Payments, Identity, Monetization or other authoritative components.

### PART I — VERIFIED REPOSITORY ARCHITECTURE

### 1\. Repository inspection

I inspected the actual Vimbai repository using the Repository Manager.

Verified commit: `c4c53bb435d4a6158ea76d0c167b5d67fb6a2357`

[View the existing invoicing crate](https://github.com/Benwellonedge28/Vimbai/tree/c4c53bb435d4a6158ea76d0c167b5d67fb6a2357/rust/crates/domains/invoicing).

### 1.1 Existing directory structure

```text
rust/crates/domains/invoicing/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── billing.rs
    ├── discounts.rs
    └── invoices.rs
```

### 1.2 Existing package manifest

```toml
[package]
name = "vimbai_service_invoicing"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Invoicing services: what a Book bills for and the plans it bills on."

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The existing package name shall be retained.

The crate already prohibits unsafe Rust.

### 1.3 Existing functional responsibilities

| Existing file | Responsibility                                           |
| ------------- | -------------------------------------------------------- |
| invoices.rs   | Customers, invoices and invoice payment records          |
| discounts.rs  | Mandatory and optional commercial discount rules         |
| billing.rs    | Subscription plans, subscriptions and upgrade quotations |
| lib.rs        | Public module declarations                               |

### 1.4 Existing source size

### 76,815 bytes

Existing Rust source across four files

invoices.rs

35,206 B

discounts.rs

25,586 B

billing.rs

14,570 B

lib.rs

1,080 B

The crate already contains substantial invoicing functionality. Its expansion should focus on correctness, lifecycle management, commercial flexibility, integration and production guarantees.

### 2\. Verified existing functions

### 2.1 Invoice and customer management

```rust
create_invoice_customer()
invoice_customers()
invoice_customer()
update_invoice_customer()
delete_invoice_customer()

create_invoice()
invoices()
invoice()
update_invoice()
delete_invoice()

record_invoice_payment()
invoice_payments()
```

### 2.2 Discount management

```rust
save_discount()
discount_rules()
quote_discounts()
apply_for()
asked_rules()
rule_date()
```

### 2.3 Subscription billing

```rust
create_plan()
list_plans()
subscribe()
subscriptions_for_company()
preview_upgrade()
```

### 3\. Existing storage records

The existing implementation declares:

| Record          | Ownership relationship |
| --------------- | ---------------------- |
| InvoiceCustomer | OWNS_INVOICE_CUSTOMER  |
| Invoice         | OWNS_INVOICE           |
| InvoicePayment  | OWNS_INVOICE_PAYMENT   |
| DiscountRule    | OWNS_DISCOUNT_RULE     |
| Plan            | OWNS_PLAN              |
| Subscription    | OWNS_SUBSCRIPTION      |

These records shall be preserved through controlled migration and compatibility contracts.

### 4\. Existing behaviours that must be considered

The source explicitly establishes several important rules:

* Customers have unique identifiers within the applicable scope.

* Invoices must reference existing customers.

* Invoice numbers must not be duplicated within the applicable scope.

* Invoice totals are checked against their line items.

* Due dates preceding invoice dates are refused.

* Percentage and fixed-amount discounts are supported.

* Discounts can be compulsory or optional.

* Discounts can apply to selected customers.

* Discount rules have effective dates.

* Invoice payments are recorded against invoices.

* Subscription plans and subscription periods are supported.

* Monetary calculations already use the shared `Money` type in relevant operations.

### 4.1 Important existing ledger boundary

The current `invoices.rs` explicitly documents that recording an invoice payment does not independently post a journal entry.

This is deliberate: Accounting is the route through which financial entries reach the ledger.

This architectural boundary must be preserved.

However, application orchestration must ensure that commercial invoice settlement and authoritative accounting recognition remain consistent end to end.

### 5\. Verified implementation weaknesses

The existing source contains several limitations that must be addressed before production readiness.

| Existing implementation                                               | Required improvement                                                 |
| --------------------------------------------------------------------- | -------------------------------------------------------------------- |
| Fixed 500-record queries                                              | Indexed lookups, cursor pagination and streaming                     |
| Fixed subscription tier prices of 0, 49, 199 and 999                  | Versioned commercial pricing contracts                               |
| Default subscription limits of 5 users, 1 company and 1,000 API calls | Configurable plan entitlements                                       |
| Subscription periods of 30, 90 or 365 days                            | Calendar-aware and contract-defined billing periods                  |
| Upgrade quotations use a fixed price table                            | Use actual applicable plan versions                                  |
| Invalid period dates can produce fallback results                     | Explicit validation and failure semantics                            |
| Universal two-decimal discount rounding                               | Currency-aware and policy-driven rounding                            |
| One-cent invoice total discrepancy tolerance                          | Explicit, documented rounding reconciliation                         |
| Invoice payment creation and invoice update are separate store calls  | Verified atomicity or recoverable coordination                       |
| Invoice deletion operation exists                                     | Restrict deletion of issued and financially recognised documents     |
| Discounts can be changed after invoice creation                       | Preserve issued document versions and require authorised adjustments |
| Five fixed invoice statuses                                           | Separate document, settlement, accounting and delivery lifecycles    |
| Payment recording does not post to the ledger                         | Application-level accounting orchestration                           |
| JSON-based domain inputs and outputs                                  | Strongly typed internal contracts with compatible wire adapters      |

The separate payment creation and invoice update calls require further inspection of the storage transaction contracts. Their presence alone does not establish that the complete operation is atomic.

### PART II — ARCHITECTURAL OWNERSHIP

### 6\. Invoicing responsibilities

Invoicing shall own the commercial documents and billing obligations that describe what one economic participant charges another.

It shall own:

* Commercial invoice creation and management.

* Customer billing profiles.

* Quotations and pro forma invoices.

* Invoice line items and commercial pricing.

* Commercial discounts and adjustments.

* Recurring billing and subscription contracts.

* Usage-based and milestone billing.

* Invoice numbering and issuance.

* Invoice payment allocation records.

* Commercial credit and debit notes.

* Invoice delivery and acceptance status.

* Outstanding commercial obligations.

* Invoice disputes and corrections.

* Electronic invoicing interoperability.

* Invoice lifecycle and historical versions.

### 7\. Non-duplication boundaries

| Component         | Authoritative responsibility                                     |
| ----------------- | ---------------------------------------------------------------- |
| Ledger Core       | Financial transaction invariants and immutable financial records |
| Accounting        | Accounting recognition, journal posting and financial statements |
| Taxation          | Tax applicability, rates, exemptions and tax calculations        |
| Inventory         | Stock quantities, movements and availability                     |
| Assets            | Asset ownership, lifecycle and depreciation                      |
| Costing           | Cost allocation and product or service costs                     |
| Finance           | Financial planning, forecasting and financial analysis           |
| Treasury          | Cash management and liquidity                                    |
| Payments          | Payment execution and settlement evidence                        |
| Identity          | Customer and counterparty identity assurance                     |
| Monetization      | Vimbai's own product subscriptions and entitlements              |
| Compliance        | Regulatory obligations and compliance decisions                  |
| Risk              | Credit, counterparty and financial risk                          |
| Documents         | General document storage and rendering infrastructure            |
| Multimodal        | OCR and document extraction                                      |
| Data              | General data processing and governance                           |
| Audit             | Independent audit and assurance                                  |
| Security          | Security policies and trust decisions                            |
| RBAC and ABAC     | Authorisation                                                    |
| Runtime           | Execution, scheduling, concurrency and recovery                  |
| Database adapters | Persistence and transaction isolation                            |
| Application       | Cross-domain business orchestration                              |
| Common            | Shared monetary, identifier and foundational types               |

These are intended ownership boundaries. The exact integration contracts must be reconciled against the respective crate implementations.

### 8\. Commercial billing versus Vimbai Monetization

Invoicing

What a Book charges its customers

Customer invoices

Commercial subscriptions

Service billing

Usage charges

Discounts

Credit notes

Monetization

What Vimbai charges its users

Vimbai subscriptions

Book-specific pricing

Feature entitlements

Trials

Commercial access policies

The existing `billing.rs` contains subscription plans with tier prices and application resource limits. These responsibilities require careful separation.

Generic commercial subscription billing belongs in Invoicing. Vimbai-specific product tiers, API entitlements and feature access policies belong in Monetization.

Monetization may consume the generic invoicing capabilities through approved application contracts rather than maintaining a second billing engine.

### 9\. Target architecture

Users · Businesses · Institutions · External systems

Application orchestration

### Vimbai Invoicing

Commercial documents and invoice lifecycle

Pricing, discounts and billing contracts

Recurring, usage and milestone billing

Settlement allocation and adjustments

Electronic invoicing and delivery

Commercial obligations and disputes

Accounting

Taxation

Payments

Identity

Inventory

Compliance

Security

Monetization

Finance

Authoritative ledger, storage and runtime infrastructure

The diagram represents logical collaboration, not permission for unrestricted domain-to-domain dependencies.

### PART III — COMPREHENSIVE DIRECTORY STRUCTURE

All following directories are proposed expansions of the verified existing implementation.

### 10\. Crate root

```text
rust/crates/domains/invoicing/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── INVOICING-DESIGN.md
├── CHANGELOG.md
├── contracts/
├── schemas/
├── policies/
├── standards/
├── templates/
├── docs/
├── src/
├── tests/
├── benches/
└── examples/
```

### 11\. Foundation and public contracts

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── billing_context.rs
│   ├── document_context.rs
│   ├── book_scope.rs
│   ├── invariants.rs
│   ├── effective_date.rs
│   ├── provenance.rs
│   ├── version.rs
│   └── validation.rs
│
├── model/
│   ├── mod.rs
│   ├── commercial_document.rs
│   ├── invoice.rs
│   ├── invoice_line.rs
│   ├── customer.rs
│   ├── billing_contract.rs
│   ├── subscription.rs
│   ├── charge.rs
│   ├── adjustment.rs
│   ├── allocation.rs
│   └── obligation.rs
│
└── contracts/
    ├── mod.rs
    ├── commands.rs
    ├── queries.rs
    ├── repository.rs
    ├── pricing_provider.rs
    ├── taxation_provider.rs
    ├── settlement_provider.rs
    ├── accounting_provider.rs
    ├── identity_provider.rs
    ├── numbering_provider.rs
    ├── policy_provider.rs
    └── operation_outcome.rs
```

Shared money, currency, dates and identifiers must be reused from Common.

Invoicing shall not introduce a competing monetary arithmetic system.

### PART IV — CUSTOMER BILLING MANAGEMENT

### 12\. Customer subsystem

```text
src/customers/
├── mod.rs
├── customer.rs
├── customer_registry.rs
├── customer_identifier.rs
├── customer_reference.rs
├── customer_status.rs
│
├── registration/
│   ├── mod.rs
│   ├── create_customer.rs
│   ├── customer_validation.rs
│   ├── duplicate_detection.rs
│   └── identity_binding.rs
│
├── profiles/
│   ├── mod.rs
│   ├── billing_profile.rs
│   ├── billing_address.rs
│   ├── delivery_address.rs
│   ├── billing_contact.rs
│   ├── customer_classification.rs
│   ├── billing_preferences.rs
│   └── customer_snapshot.rs
│
├── commercial_terms/
│   ├── mod.rs
│   ├── payment_terms.rs
│   ├── preferred_currency.rs
│   ├── pricing_agreement.rs
│   ├── discount_eligibility.rs
│   ├── credit_policy_binding.rs
│   └── tax_profile_binding.rs
│
└── lifecycle/
    ├── mod.rs
    ├── activation.rs
    ├── update.rs
    ├── suspension.rs
    ├── archival.rs
    └── reference_preservation.rs
```

The existing `InvoiceCustomer` record shall be expanded through this subsystem.

A customer does not need to have a Vimbai account.

Identity owns the customer's legal identity. Invoicing owns the commercial billing relationship and the historical customer information applicable to an issued invoice.

### PART V — COMMERCIAL DOCUMENTS

### 13\. Invoice subsystem

```text
src/invoices/
├── mod.rs
├── invoice.rs
├── invoice_registry.rs
├── invoice_header.rs
├── invoice_reference.rs
├── invoice_type.rs
├── invoice_version.rs
├── invoice_snapshot.rs
│
├── creation/
│   ├── mod.rs
│   ├── draft.rs
│   ├── manual_invoice.rs
│   ├── generated_invoice.rs
│   ├── imported_invoice.rs
│   ├── contract_invoice.rs
│   └── invoice_builder.rs
│
├── lines/
│   ├── mod.rs
│   ├── line_item.rs
│   ├── goods_line.rs
│   ├── service_line.rs
│   ├── subscription_line.rs
│   ├── usage_line.rs
│   ├── milestone_line.rs
│   ├── expense_line.rs
│   ├── adjustment_line.rs
│   ├── quantity.rs
│   ├── unit_price.rs
│   ├── unit_of_measure_binding.rs
│   └── line_reference.rs
│
├── totals/
│   ├── mod.rs
│   ├── line_total.rs
│   ├── subtotal.rs
│   ├── discount_total.rs
│   ├── charge_total.rs
│   ├── tax_total_binding.rs
│   ├── gross_total.rs
│   ├── net_total.rs
│   ├── payable_total.rs
│   └── rounding_reconciliation.rs
│
├── validation/
│   ├── mod.rs
│   ├── customer_validation.rs
│   ├── line_validation.rs
│   ├── date_validation.rs
│   ├── currency_validation.rs
│   ├── total_validation.rs
│   ├── numbering_validation.rs
│   ├── tax_evidence_validation.rs
│   └── issuance_validation.rs
│
└── lifecycle/
    ├── mod.rs
    ├── draft.rs
    ├── submission.rs
    ├── approval.rs
    ├── issuance.rs
    ├── revision.rs
    ├── cancellation.rs
    ├── voiding.rs
    └── archival.rs
```

### 14\. Commercial document types

```text
src/documents/
├── mod.rs
├── document_type.rs
├── document_registry.rs
├── document_relationship.rs
│
├── quotations/
│   ├── mod.rs
│   ├── quotation.rs
│   ├── quotation_line.rs
│   ├── quotation_validity.rs
│   ├── acceptance.rs
│   ├── rejection.rs
│   └── invoice_conversion.rs
│
├── proforma/
│   ├── mod.rs
│   ├── proforma_invoice.rs
│   ├── commercial_terms.rs
│   ├── validity.rs
│   └── invoice_conversion.rs
│
├── commercial/
│   ├── mod.rs
│   ├── standard_invoice.rs
│   ├── commercial_invoice.rs
│   ├── tax_invoice_binding.rs
│   ├── simplified_invoice.rs
│   ├── consolidated_invoice.rs
│   └── self_billing_invoice.rs
│
├── adjustments/
│   ├── mod.rs
│   ├── credit_note.rs
│   ├── debit_note.rs
│   ├── supplementary_invoice.rs
│   ├── replacement_invoice.rs
│   └── adjustment_reference.rs
│
└── acknowledgements/
    ├── mod.rs
    ├── payment_acknowledgement.rs
    ├── receipt_binding.rs
    ├── settlement_confirmation.rs
    └── delivery_acknowledgement.rs
```

| Document                | Commercial purpose                                    |
| ----------------------- | ----------------------------------------------------- |
| Quotation               | Proposed commercial terms                             |
| Pro forma invoice       | Preliminary billing information                       |
| Invoice                 | Formal commercial billing obligation                  |
| Tax invoice             | Invoice satisfying applicable tax requirements        |
| Credit note             | Reduction of a previous commercial charge             |
| Debit note              | Increase or correction of a commercial charge         |
| Supplementary invoice   | Additional billing                                    |
| Consolidated invoice    | Multiple eligible charges combined                    |
| Self-billing invoice    | Buyer-generated invoice under an applicable agreement |
| Payment acknowledgement | Evidence of recorded settlement                       |

A quotation or pro forma invoice must not automatically create an accounting receivable.

Accounting determines recognition according to the applicable accounting principles and facts.

### PART VI — INVOICE LIFECYCLE

### 15\. Independent state dimensions

The existing five statuses shall evolve into separate lifecycle dimensions.

| Dimension  | Illustrative states                                   |
| ---------- | ----------------------------------------------------- |
| Document   | Draft, submitted, approved, issued, cancelled, voided |
| Settlement | Unpaid, partially settled, settled, overpaid          |
| Accounting | Not requested, pending, recognised, failed, reversed  |
| Delivery   | Pending, sent, delivered, rejected                    |
| Dispute    | None, opened, under review, resolved                  |
| Regulatory | Not applicable, pending, accepted, rejected           |
| Collection | Current, overdue, escalated, closed                   |

An invoice can simultaneously be issued, partially settled, overdue, delivered and disputed.

These conditions must not be compressed into one ambiguous status.

Illustrative commercial lifecycle. Settlement and adjustments are independently tracked dimensions, not destructive replacements of issued documents.

### 16\. Issued document integrity

Once issued, the original commercial invoice must remain historically reproducible.

Changes shall occur through authorised mechanisms such as credit notes, debit notes, replacement documents, cancellation and accounting reversals where applicable.

Draft invoices may be edited freely within applicable permissions.

Issued invoices must not be silently rewritten.

### PART VII — NUMBERING AND DOCUMENT IDENTIFICATION

### 17\. Numbering subsystem

```text
src/numbering/
├── mod.rs
├── numbering_policy.rs
├── numbering_scheme.rs
├── numbering_context.rs
├── number_format.rs
├── number_registry.rs
├── number_validation.rs
│
├── sequences/
│   ├── mod.rs
│   ├── sequence_reference.rs
│   ├── sequence_allocation.rs
│   ├── sequence_reservation.rs
│   ├── sequence_scope.rs
│   ├── sequence_period.rs
│   └── sequence_reconciliation.rs
│
├── distributed/
│   ├── mod.rs
│   ├── namespace_allocation.rs
│   ├── offline_reservation.rs
│   ├── collision_detection.rs
│   ├── conflicting_numbers.rs
│   └── reconciliation.rs
│
└── compliance/
    ├── mod.rs
    ├── statutory_requirements.rs
    ├── sequence_gap_evidence.rs
    ├── cancelled_number.rs
    └── regulatory_binding.rs
```

Numbering shall support organisation, Book, branch, department, jurisdiction, fiscal period and document-type scopes.

Invoice identifiers must remain separate from human-readable invoice numbers.

Offline numbering must use permitted namespaces or reserved sequences. Where regulations require online clearance before issuance, the offline document must remain provisional until clearance succeeds.

### PART VIII — COMMERCIAL PRICING

### 18\. Pricing subsystem

```text
src/pricing/
├── mod.rs
├── price.rs
├── price_definition.rs
├── pricing_context.rs
├── pricing_policy.rs
├── price_version.rs
│
├── price_lists/
│   ├── mod.rs
│   ├── price_list.rs
│   ├── price_list_item.rs
│   ├── customer_price_list.rs
│   ├── regional_price_list.rs
│   └── effective_pricing.rs
│
├── models/
│   ├── mod.rs
│   ├── fixed_price.rs
│   ├── unit_price.rs
│   ├── volume_price.rs
│   ├── graduated_price.rs
│   ├── tiered_price.rs
│   ├── package_price.rs
│   ├── negotiated_price.rs
│   ├── minimum_charge.rs
│   └── custom_pricing.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── price_resolution.rs
│   ├── pricing_precedence.rs
│   ├── price_evaluation.rs
│   ├── pricing_explanation.rs
│   └── pricing_snapshot.rs
│
└── governance/
    ├── mod.rs
    ├── price_override.rs
    ├── override_approval.rs
    ├── price_change.rs
    └── historical_price.rs
```

Pricing determines what the customer is charged.

Costing determines what goods and services cost the organisation.

These are different responsibilities.

### 19\. Discount subsystem

The existing `discounts.rs` shall be expanded into:

```text
src/discounts/
├── mod.rs
├── discount.rs
├── discount_rule.rs
├── discount_registry.rs
├── discount_version.rs
├── applied_discount.rs
│
├── types/
│   ├── mod.rs
│   ├── percentage.rs
│   ├── fixed_amount.rs
│   ├── volume.rs
│   ├── promotional.rs
│   ├── loyalty.rs
│   ├── early_payment.rs
│   ├── contractual.rs
│   └── negotiated.rs
│
├── eligibility/
│   ├── mod.rs
│   ├── customer_eligibility.rs
│   ├── product_eligibility.rs
│   ├── service_eligibility.rs
│   ├── quantity_threshold.rs
│   ├── value_threshold.rs
│   ├── effective_period.rs
│   └── usage_restrictions.rs
│
├── application/
│   ├── mod.rs
│   ├── compulsory.rs
│   ├── optional.rs
│   ├── manual.rs
│   ├── line_discount.rs
│   ├── invoice_discount.rs
│   ├── stacking.rs
│   ├── exclusivity.rs
│   ├── precedence.rs
│   └── allocation.rs
│
└── evaluation/
    ├── mod.rs
    ├── rule_evaluation.rs
    ├── discount_quote.rs
    ├── discount_calculation.rs
    ├── rounding_binding.rs
    ├── tax_treatment_binding.rs
    ├── discount_explanation.rs
    └── historical_snapshot.rs
```

The existing mandatory and optional discount behaviours shall be preserved.

However, the current universal assumption that discounts reduce the taxable amount must be replaced with authoritative tax-treatment evidence.

Discount stacking, zero-value invoices and promotional eligibility shall be governed by applicable commercial and regulatory policies.

### 20\. Commercial charges

```text
src/charges/
├── mod.rs
├── charge.rs
├── charge_definition.rs
├── charge_registry.rs
├── charge_policy.rs
│
├── types/
│   ├── mod.rs
│   ├── delivery_charge.rs
│   ├── service_charge.rs
│   ├── handling_charge.rs
│   ├── administrative_charge.rs
│   ├── convenience_charge.rs
│   ├── late_payment_charge.rs
│   └── contractual_charge.rs
│
└── evaluation/
    ├── mod.rs
    ├── charge_eligibility.rs
    ├── charge_calculation.rs
    ├── charge_allocation.rs
    ├── charge_waiver.rs
    └── tax_treatment_binding.rs
```

Interest and financing calculations must use the appropriate authoritative Finance or calculation capabilities.

Invoicing records the applicable commercial charge and its supporting evidence.

### PART IX — EXACT MONETARY CALCULATIONS

### 21\. Monetary contracts

```text
src/monetary/
├── mod.rs
├── invoice_money.rs
├── monetary_context.rs
├── currency_binding.rs
├── quantity_binding.rs
├── exchange_rate_binding.rs
├── conversion_snapshot.rs
├── rounding_policy_binding.rs
├── rounding_allocation.rs
├── monetary_validation.rs
└── monetary_reconciliation.rs
```

Vimbai shall reuse the authoritative Common monetary type and the existing six-decimal wire policy, rather than introducing binary floating-point financial arithmetic.

Requirements include:

* Exact monetary calculations.

* Currency-aware rounding.

* Configurable quantity precision.

* Explicit transaction and functional currencies.

* Historical exchange-rate evidence.

* Reproducible calculation order.

* Explicit rounding adjustments.

* No silent monetary truncation.

* No universal two-decimal assumption.

* No conversion of invalid monetary inputs into zero.

### 22\. Invoice calculation illustration

### Illustrative invoice calculation

Quantity

Unit price (USD)

Discount

10%

Illustrative tax rate

15%

Subtotal

$1,000.00

Discount

-$100.00

Taxable amount

$900.00

Tax

$135.00

Invoice total

### $1,035.00

Illustrative calculation only. Production arithmetic must use Vimbai's exact monetary types and authoritative tax policies.

### PART X — COMMERCIAL BILLING ENGINE

### 23\. Billing foundation

The existing `billing.rs` shall be expanded into a general-purpose commercial billing subsystem.

```text
src/billing/
├── mod.rs
├── billing_engine.rs
├── billing_context.rs
├── billing_contract.rs
├── billing_policy.rs
├── billing_account.rs
├── billing_period.rs
├── billing_cycle.rs
│
├── calendars/
│   ├── mod.rs
│   ├── billing_calendar.rs
│   ├── calendar_period.rs
│   ├── billing_anchor.rs
│   ├── anniversary.rs
│   ├── business_day_binding.rs
│   └── timezone_binding.rs
│
├── execution/
│   ├── mod.rs
│   ├── billing_run.rs
│   ├── billing_preview.rs
│   ├── billing_generation.rs
│   ├── billing_validation.rs
│   ├── billing_finalisation.rs
│   └── billing_receipt.rs
│
├── aggregation/
│   ├── mod.rs
│   ├── charge_aggregation.rs
│   ├── consolidated_billing.rs
│   ├── split_billing.rs
│   ├── customer_grouping.rs
│   └── billing_partition.rs
│
└── recovery/
    ├── mod.rs
    ├── interrupted_billing.rs
    ├── duplicate_run_detection.rs
    ├── partial_run_reconciliation.rs
    └── billing_recovery.rs
```

Billing periods shall support any applicable contractual interval, including daily, weekly, monthly, quarterly, annual, custom calendar and event-triggered periods.

A calendar month must not automatically be treated as 30 days.

### 24\. Subscription plans

```text
src/subscriptions/
├── mod.rs
├── subscription.rs
├── subscription_registry.rs
├── subscription_contract.rs
├── subscription_status.rs
│
├── plans/
│   ├── mod.rs
│   ├── plan.rs
│   ├── plan_registry.rs
│   ├── plan_version.rs
│   ├── plan_price.rs
│   ├── plan_component.rs
│   ├── plan_billing_terms.rs
│   └── plan_availability.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── enrolment.rs
│   ├── activation.rs
│   ├── renewal.rs
│   ├── suspension.rs
│   ├── resumption.rs
│   ├── cancellation.rs
│   ├── expiry.rs
│   └── reactivation.rs
│
├── changes/
│   ├── mod.rs
│   ├── upgrade.rs
│   ├── downgrade.rs
│   ├── plan_change.rs
│   ├── quantity_change.rs
│   ├── effective_change.rs
│   └── change_preview.rs
│
├── trials/
│   ├── mod.rs
│   ├── commercial_trial.rs
│   ├── trial_period.rs
│   ├── trial_conversion.rs
│   └── trial_expiry.rs
│
└── proration/
    ├── mod.rs
    ├── proration_policy.rs
    ├── elapsed_period.rs
    ├── remaining_period.rs
    ├── unused_service_credit.rs
    ├── additional_service_charge.rs
    ├── proration_calculation.rs
    └── proration_explanation.rs
```

The existing fixed upgrade price table shall be retired from authoritative commercial billing.

Upgrade and downgrade quotations must reference the applicable plan versions and contractual proration rules.

Vimbai-specific trial policies and feature entitlements remain with Monetization.

### 25\. Recurring billing

```text
src/recurring/
├── mod.rs
├── recurring_contract.rs
├── recurring_schedule.rs
├── recurring_template.rs
├── recurrence_rule.rs
├── next_billing_date.rs
├── recurring_generation.rs
├── skipped_occurrence.rs
├── missed_occurrence.rs
├── catch_up_billing.rs
├── duplicate_prevention.rs
└── scheduler_binding.rs
```

Runtime shall execute scheduled workloads. Invoicing shall determine what constitutes an eligible billing occurrence.

### 26\. Usage-based billing

```text
src/usage_billing/
├── mod.rs
├── usage_contract.rs
├── usage_meter_reference.rs
├── usage_event.rs
├── usage_period.rs
│
├── measurement/
│   ├── mod.rs
│   ├── measurement_binding.rs
│   ├── quantity_validation.rs
│   ├── duplicate_usage.rs
│   ├── late_usage.rs
│   └── corrected_usage.rs
│
├── rating/
│   ├── mod.rs
│   ├── unit_rating.rs
│   ├── volume_rating.rs
│   ├── graduated_rating.rs
│   ├── included_usage.rs
│   ├── overage_rating.rs
│   └── minimum_commitment.rs
│
└── aggregation/
    ├── mod.rs
    ├── usage_aggregation.rs
    ├── period_finalisation.rs
    ├── usage_invoice.rs
    └── usage_reconciliation.rs
```

Examples include electricity, water, telecommunications, cloud services, transportation, professional services and machine usage.

Invoicing shall consume authoritative measurements rather than implementing every metering system.

### 27\. Project and milestone billing

```text
src/milestone_billing/
├── mod.rs
├── project_reference.rs
├── milestone_reference.rs
├── billing_milestone.rs
├── milestone_acceptance.rs
├── completion_evidence.rs
├── progress_billing.rs
├── percentage_billing.rs
├── retention_amount.rs
├── retention_release.rs
├── change_order_binding.rs
└── milestone_invoice.rs
```

This supports construction, engineering, consulting, manufacturing and long-term service contracts.

Project management owns actual project progress. Accounting owns revenue recognition.

### 28\. Additional billing models

```text
src/billing_models/
├── mod.rs
├── billing_model.rs
├── model_registry.rs
├── prepaid.rs
├── postpaid.rs
├── advance_billing.rs
├── arrears_billing.rs
├── deposit_billing.rs
├── installment_billing.rs
├── time_based_billing.rs
├── expense_reimbursement.rs
├── minimum_commitment.rs
├── hybrid_billing.rs
└── custom_billing.rs
```

New billing models shall be introduced through extensible contracts rather than modifying every existing billing workflow.

### PART XI — COMMERCIAL CONTRACTS AND PAYMENT TERMS

### 29\. Billing agreements

```text
src/agreements/
├── mod.rs
├── billing_agreement.rs
├── agreement_reference.rs
├── agreement_version.rs
├── agreement_parties.rs
├── agreement_validity.rs
├── commercial_terms.rs
├── pricing_terms.rs
├── billing_frequency.rs
├── settlement_terms.rs
├── adjustment_terms.rs
├── cancellation_terms.rs
├── amendment.rs
└── agreement_snapshot.rs
```

Invoicing shall maintain billing-specific terms and references to broader commercial contracts.

It shall not become a general legal contract management system.

### 30\. Payment terms

```text
src/payment_terms/
├── mod.rs
├── payment_term.rs
├── payment_term_registry.rs
├── due_date_calculation.rs
├── immediate_payment.rs
├── deferred_payment.rs
├── installment_schedule.rs
├── grace_period.rs
├── early_payment_terms.rs
├── business_day_adjustment.rs
├── payment_term_override.rs
└── payment_term_snapshot.rs
```

Terms shall support configurable settlement schedules, contractual grace periods and installment obligations.

### PART XII — SETTLEMENT AND PAYMENT ALLOCATION

### 31\. Settlement subsystem

```text
src/settlement/
├── mod.rs
├── settlement.rs
├── settlement_reference.rs
├── settlement_status.rs
├── settlement_evidence.rs
│
├── recording/
│   ├── mod.rs
│   ├── payment_record.rs
│   ├── payment_confirmation.rs
│   ├── external_payment.rs
│   ├── manual_payment_evidence.rs
│   └── settlement_validation.rs
│
├── allocation/
│   ├── mod.rs
│   ├── allocation.rs
│   ├── allocation_policy.rs
│   ├── single_invoice.rs
│   ├── multiple_invoices.rs
│   ├── partial_allocation.rs
│   ├── automatic_allocation.rs
│   ├── manual_allocation.rs
│   ├── unallocated_payment.rs
│   └── allocation_reversal.rs
│
├── balances/
│   ├── mod.rs
│   ├── commercial_balance.rs
│   ├── outstanding_amount.rs
│   ├── settled_amount.rs
│   ├── overpayment.rs
│   ├── customer_credit.rs
│   └── balance_reconciliation.rs
│
├── adjustments/
│   ├── mod.rs
│   ├── payment_reversal.rs
│   ├── refund_binding.rs
│   ├── credit_application.rs
│   ├── offset_binding.rs
│   └── settlement_correction.rs
│
└── reconciliation/
    ├── mod.rs
    ├── payment_evidence_binding.rs
    ├── accounting_reference.rs
    ├── unmatched_payment.rs
    ├── conflicting_settlement.rs
    ├── uncertain_outcome.rs
    └── reconciliation_result.rs
```

Invoicing shall not transfer money.

It shall consume payment evidence from authorised payment systems or record appropriately authorised external settlement evidence.

### 32\. End-to-end payment workflow

Payment evidence received

External or authorised manual settlement evidence

Application orchestration

Validate scope, authority and operation identity

Invoicing

Determine eligible invoice allocation

Accounting

Determine and submit financial recognition

Ledger Core

Preserve the authoritative financial transaction

Invoicing reconciliation

Confirm allocation and settlement against the authoritative outcome

Continuous reporting

Expose committed financial and commercial state

Where all changes cannot participate in one authoritative transaction, the application shall coordinate durable, idempotent operations with explicit pending and reconciliation states.

A failed response must not cause duplicate financial effects.

An invoice must not be presented as fully reconciled when its authoritative accounting outcome is unknown.

### PART XIII — CREDIT, DEBIT AND COMMERCIAL ADJUSTMENTS

### 33\. Adjustment management

```text
src/adjustments/
├── mod.rs
├── adjustment.rs
├── adjustment_reason.rs
├── adjustment_policy.rs
├── adjustment_reference.rs
│
├── credit_notes/
│   ├── mod.rs
│   ├── credit_note_creation.rs
│   ├── partial_credit.rs
│   ├── full_credit.rs
│   ├── return_credit_binding.rs
│   └── credit_note_issuance.rs
│
├── debit_notes/
│   ├── mod.rs
│   ├── debit_note_creation.rs
│   ├── additional_charge.rs
│   ├── underbilling_correction.rs
│   └── debit_note_issuance.rs
│
├── corrections/
│   ├── mod.rs
│   ├── pricing_correction.rs
│   ├── quantity_correction.rs
│   ├── discount_correction.rs
│   ├── tax_correction_binding.rs
│   └── currency_correction.rs
│
└── lifecycle/
    ├── mod.rs
    ├── proposal.rs
    ├── approval.rs
    ├── application.rs
    ├── accounting_binding.rs
    └── reconciliation.rs
```

Commercial adjustments shall reference the original invoice and preserve its historical contents.

Ledger corrections remain with Accounting and Ledger Core.

### PART XIV — TAXATION AND REGULATORY INVOICING

### 34\. Tax integration

```text
src/taxation/
├── mod.rs
├── tax_context.rs
├── tax_request.rs
├── tax_result_binding.rs
├── tax_snapshot.rs
├── line_tax_binding.rs
├── invoice_tax_binding.rs
├── inclusive_price_binding.rs
├── exclusive_price_binding.rs
├── exemption_binding.rs
├── withholding_binding.rs
├── reverse_charge_binding.rs
├── tax_rounding_binding.rs
├── tax_adjustment_binding.rs
└── tax_evidence_validation.rs
```

Invoicing shall supply commercial facts to the authoritative taxation component.

It must not independently maintain tax rates, tax laws or competing tax calculation algorithms.

### 35\. Regulatory document requirements

```text
src/regulatory/
├── mod.rs
├── regulatory_context.rs
├── jurisdiction_binding.rs
├── invoice_requirements.rs
├── mandatory_fields.rs
├── registration_evidence.rs
├── statutory_numbering.rs
├── fiscalisation_binding.rs
├── clearance_binding.rs
├── regulatory_submission.rs
├── regulatory_response.rs
├── regulatory_status.rs
└── compliance_evidence.rs
```

This shall support applicable fiscalisation and electronic invoice clearance systems without hardcoding one country's requirements into the core.

### PART XV — ELECTRONIC INVOICING

### 36\. Electronic invoicing subsystem

```text
src/e_invoicing/
├── mod.rs
├── electronic_invoice.rs
├── electronic_document.rs
├── interoperability_profile.rs
├── format_registry.rs
│
├── formats/
│   ├── mod.rs
│   ├── ubl_binding.rs
│   ├── cii_binding.rs
│   ├── peppol_binding.rs
│   ├── factur_x_binding.rs
│   ├── edifact_binding.rs
│   └── custom_format.rs
│
├── mapping/
│   ├── mod.rs
│   ├── semantic_mapping.rs
│   ├── party_mapping.rs
│   ├── line_mapping.rs
│   ├── monetary_mapping.rs
│   ├── tax_mapping.rs
│   └── extension_mapping.rs
│
├── validation/
│   ├── mod.rs
│   ├── schema_validation.rs
│   ├── semantic_validation.rs
│   ├── profile_validation.rs
│   └── validation_result.rs
│
├── exchange/
│   ├── mod.rs
│   ├── outbound_document.rs
│   ├── inbound_document.rs
│   ├── transmission_binding.rs
│   ├── acknowledgement.rs
│   ├── rejection.rs
│   └── exchange_reconciliation.rs
│
└── integrity/
    ├── mod.rs
    ├── canonical_document.rs
    ├── document_digest_binding.rs
    ├── signature_binding.rs
    ├── authenticity_binding.rs
    └── verification_receipt.rs
```

### 37\. International interoperability targets

| Standard             | Purpose                                      |
| -------------------- | -------------------------------------------- |
| UBL                  | Structured commercial documents              |
| UN/CEFACT CII        | Cross-industry invoicing                     |
| EN 16931             | Electronic invoice semantic interoperability |
| Peppol BIS Billing   | Business invoice exchange                    |
| Factur-X and ZUGFeRD | Hybrid electronic invoices                   |
| UN/EDIFACT INVOIC    | Electronic commercial document exchange      |
| ISO 4217             | Currency interoperability                    |
| ISO 8601             | Date and time interoperability               |

Applicable versions and jurisdiction-specific profiles must be selected through configuration.

These are proposed interoperability targets, not verified certifications.

### PART XVI — DOCUMENT PRESENTATION AND DELIVERY

### 38\. Invoice presentation

```text
src/presentation/
├── mod.rs
├── invoice_view.rs
├── presentation_context.rs
├── template_reference.rs
├── template_variables.rs
├── document_branding.rs
├── locale_binding.rs
├── language_binding.rs
├── currency_display.rs
├── document_layout_binding.rs
├── pdf_rendering_binding.rs
├── printable_document.rs
└── accessibility_requirements.rs
```

The general PDF rendering and document storage engines shall remain outside Invoicing.

### 39\. Delivery management

```text
src/delivery/
├── mod.rs
├── delivery_request.rs
├── delivery_channel.rs
├── delivery_status.rs
├── recipient_reference.rs
├── email_binding.rs
├── messaging_binding.rs
├── customer_portal_binding.rs
├── electronic_exchange_binding.rs
├── delivery_receipt.rs
├── delivery_failure.rs
├── retry_binding.rs
└── delivery_history.rs
```

Invoices shall be shareable through supported communication channels, printable documents, electronic exchanges and authorised customer portals.

Delivery does not automatically establish customer acceptance.

### PART XVII — COLLECTIONS AND COMMERCIAL DISPUTES

### 40\. Outstanding invoice management

```text
src/collections/
├── mod.rs
├── collection_context.rs
├── outstanding_invoice.rs
├── overdue_invoice.rs
├── overdue_calculation.rs
├── aging_policy.rs
├── aging_projection.rs
├── reminder_policy.rs
├── reminder_binding.rs
├── collection_escalation.rs
├── payment_arrangement.rs
├── promised_payment.rs
└── collection_history.rs
```

Commercial aging projections shall remain distinguishable from authoritative accounting receivable balances.

Credit risk assessment and impairment recognition belong to Risk and Accounting respectively.

### 41\. Invoice disputes

```text
src/disputes/
├── mod.rs
├── dispute.rs
├── dispute_registry.rs
├── dispute_reason.rs
├── disputed_line.rs
├── disputed_amount.rs
├── dispute_evidence.rs
├── customer_response.rs
├── internal_review.rs
├── proposed_resolution.rs
├── resolution_approval.rs
├── adjustment_binding.rs
├── dispute_closure.rs
└── dispute_history.rs
```

A disputed invoice must remain traceable without automatically erasing its commercial or financial obligations.

### PART XVIII — OFFLINE-FIRST AND DISTRIBUTED INVOICING

### 42\. Offline operation

```text
src/offline/
├── mod.rs
├── offline_context.rs
├── local_customer_registration.rs
├── local_invoice_creation.rs
├── local_pricing_snapshot.rs
├── cached_tax_evidence.rs
├── offline_numbering.rs
├── provisional_invoice.rs
├── local_settlement_evidence.rs
├── deferred_delivery.rs
├── deferred_clearance.rs
├── synchronisation_binding.rs
└── reconciliation.rs
```

| Operation                                | Offline support                                  |
| ---------------------------------------- | ------------------------------------------------ |
| Create customers                         | Yes                                              |
| Create quotations                        | Yes                                              |
| Prepare invoices                         | Yes                                              |
| Calculate commercial totals              | Yes                                              |
| Apply available discount policies        | Yes                                              |
| Record external payment evidence         | Yes                                              |
| Issue invoices                           | Subject to numbering and regulatory requirements |
| Deliver electronically                   | Deferred where connectivity is required          |
| Verify live external payments            | Requires authoritative evidence                  |
| Obtain mandatory online fiscal clearance | Deferred                                         |
| Synchronise records                      | Upon permitted connectivity                      |

Vimbai must remain useful without internet connectivity.

However, offline operation must not falsely claim successful payment confirmation, fiscal clearance or remote delivery.

### 43\. Distributed operation

```text
src/distributed/
├── mod.rs
├── distributed_invoice_reference.rs
├── authority_scope.rs
├── namespace_binding.rs
├── distributed_numbering.rs
├── billing_partition.rs
├── distributed_billing_run.rs
├── duplicate_generation.rs
├── invoice_version_conflict.rs
├── settlement_conflict.rs
├── authority_transfer.rs
├── partition_context.rs
├── federation_binding.rs
└── reconciliation_binding.rs
```

Distributed installations shall support independent organisations and Books without requiring a universal central invoicing server.

The crate must not implement another consensus protocol, distributed database or replication engine.

### PART XIX — CONCURRENCY AND RESILIENCE

### 44\. Concurrency

```text
src/concurrency/
├── mod.rs
├── operation_identity.rs
├── expected_version.rs
├── invoice_revision_guard.rs
├── customer_uniqueness_guard.rs
├── invoice_number_guard.rs
├── issuance_guard.rs
├── settlement_allocation_guard.rs
├── adjustment_guard.rs
├── subscription_change_guard.rs
├── recurring_generation_guard.rs
├── usage_aggregation_guard.rs
├── conflict_classification.rs
└── reconciliation_binding.rs
```

| Concurrent operation               | Required guarantee                       |
| ---------------------------------- | ---------------------------------------- |
| Simultaneous customer registration | No duplicate scoped identifiers          |
| Simultaneous invoice issuance      | No conflicting invoice numbers           |
| Repeated billing execution         | No duplicate billing occurrence          |
| Concurrent payments                | No lost settlement updates               |
| Concurrent payment allocations     | No unauthorised over-allocation          |
| Concurrent credit notes            | No excessive commercial credit           |
| Simultaneous invoice revisions     | No silent lost updates                   |
| Concurrent subscription changes    | Deterministic version-consistent results |
| Independent organisations          | Failure and data isolation               |

Invoicing defines commercial invariants. Runtime and database adapters enforce the necessary execution and persistence guarantees.

### 45\. Resilience and recovery

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── interrupted_invoice_creation.rs
├── interrupted_issuance.rs
├── interrupted_billing_run.rs
├── interrupted_settlement.rs
├── interrupted_adjustment.rs
├── interrupted_subscription_change.rs
├── uncertain_accounting_outcome.rs
├── uncertain_regulatory_outcome.rs
├── duplicate_operation_detection.rs
├── recovery_plan.rs
├── reconciliation.rs
└── recovery_verification.rs
```

| Failure                            | Required response                         |
| ---------------------------------- | ----------------------------------------- |
| Power loss during invoice issuance | Recover committed state or safely resume  |
| Process failure during billing     | Reconcile billing occurrence before retry |
| Database failure                   | Prevent unsupported success responses     |
| Payment confirmation lost          | Reconcile authoritative payment evidence  |
| Accounting timeout                 | Preserve uncertain accounting status      |
| Fiscal clearance timeout           | Query authoritative clearance outcome     |
| Duplicate network request          | Return or reconcile existing operation    |
| Network partition                  | Preserve valid local authority            |
| Storage exhaustion                 | Reject unsafe writes                      |
| Failure in another organisation    | Contain the affected workload             |

### 46\. Fundamental guarantees

| Guarantee       | Invoicing requirement                                       |
| --------------- | ----------------------------------------------------------- |
| Atomicity       | Commercial transitions remain consistent                    |
| Consistency     | Invoice totals, adjustments and allocations reconcile       |
| Isolation       | No unauthorised cross-Book operations                       |
| Durability      | Committed documents survive interruption                    |
| Immutability    | Issued document history remains preserved                   |
| Determinism     | Identical calculation inputs reproduce the same results     |
| Idempotency     | Repeated operations do not duplicate charges                |
| Traceability    | Commercial amounts reference supporting evidence            |
| Recoverability  | Interrupted workflows reconcile safely                      |
| Reproducibility | Historical invoices retain applicable calculation snapshots |
| Availability    | Independent Books continue where dependencies permit        |
| Scalability     | Workloads grow without arbitrary architectural limits       |

### PART XX — SECURITY AND PRIVACY

### 47\. Security integration

```text
src/security/
├── mod.rs
├── authenticated_actor_binding.rs
├── book_scope_binding.rs
├── organisation_scope_binding.rs
├── customer_access_binding.rs
├── permission_binding.rs
├── approval_binding.rs
├── segregation_of_duties.rs
├── pricing_override_authorisation.rs
├── invoice_issuance_authorisation.rs
├── settlement_authorisation.rs
├── adjustment_authorisation.rs
├── export_authorisation.rs
├── sensitive_data_binding.rs
└── security_evidence.rs
```

Security must apply to every commercial operation, including offline and bulk workloads.

The crate shall not trust unsupported client assertions about approval, payment confirmation, tax clearance or accounting success.

### 48\. Commercial fraud evidence

```text
src/fraud_evidence/
├── mod.rs
├── duplicate_invoice_signal.rs
├── duplicate_payment_signal.rs
├── altered_invoice_signal.rs
├── unusual_discount_signal.rs
├── suspicious_adjustment_signal.rs
├── inconsistent_customer_signal.rs
├── unsupported_settlement_signal.rs
├── evidence_reference.rs
├── risk_escalation_binding.rs
└── incident_binding.rs
```

Invoicing shall generate relevant commercial inconsistency evidence.

Authoritative fraud assessments remain with the appropriate risk and security components.

### PART XXI — CONTINUOUS ACCOUNTING INTEGRATION

### 49\. Accounting integration

```text
src/accounting/
├── mod.rs
├── accounting_context.rs
├── accounting_request.rs
├── commercial_fact.rs
├── invoice_issuance_fact.rs
├── settlement_fact.rs
├── credit_note_fact.rs
├── debit_note_fact.rs
├── advance_billing_fact.rs
├── deferred_revenue_fact.rs
├── accounting_reference.rs
├── recognition_status.rs
├── reversal_binding.rs
└── accounting_reconciliation.rs
```

This directory shall contain integration contracts, not accounting principles or journal posting implementations.

### Continuous processing requirement

When an invoice or settlement is recognised through the authoritative accounting workflow, its financial effects should become available to financial statements without requiring the user to wait for month-end or year-end closing.

Commercial invoice issuance and accounting revenue recognition are not always the same event.

Accounting must determine the correct treatment.

### Continuous commercial-to-financial processing

1

Commercial event

Invoice issued, adjusted or settled

2

Accounting recognition

Applicable recognition and classification

3

Ledger commit

Authoritative financial transaction

4

Projection update

Committed balances and reporting views

5

User access

Statements available at the requested time

### PART XXII — CROSS-DOMAIN CONTRACTS

### 50\. Integration structure

```text
src/integration/
├── mod.rs
├── identity/
│   ├── mod.rs
│   ├── customer_identity.rs
│   └── counterparty_assurance.rs
├── inventory/
│   ├── mod.rs
│   ├── product_reference.rs
│   ├── delivery_evidence.rs
│   └── return_evidence.rs
├── costing/
│   ├── mod.rs
│   └── cost_reference.rs
├── finance/
│   ├── mod.rs
│   └── financing_terms_binding.rs
├── payments/
│   ├── mod.rs
│   ├── payment_reference.rs
│   ├── settlement_evidence.rs
│   └── refund_reference.rs
├── monetization/
│   ├── mod.rs
│   ├── subscription_billing_contract.rs
│   └── entitlement_reference.rs
├── compliance/
│   ├── mod.rs
│   └── regulatory_requirements.rs
├── risk/
│   ├── mod.rs
│   └── credit_assessment_binding.rs
├── documents/
│   ├── mod.rs
│   └── document_reference.rs
├── multimodal/
│   ├── mod.rs
│   └── extracted_invoice_binding.rs
└── audit/
    ├── mod.rs
    ├── commercial_evidence.rs
    └── historical_document_evidence.rs
```

Each binding shall use approved interfaces and application composition.

No cyclic dependencies or duplicated domain engines shall be introduced.

### PART XXIII — EVENTS, QUERIES AND REPORTING

### 51\. Domain events

```text
src/events/
├── mod.rs
├── invoicing_event.rs
├── customer_registered.rs
├── quotation_accepted.rs
├── invoice_created.rs
├── invoice_issued.rs
├── invoice_adjusted.rs
├── invoice_voided.rs
├── invoice_delivered.rs
├── payment_allocated.rs
├── invoice_settled.rs
├── settlement_reversed.rs
├── invoice_overdue.rs
├── dispute_opened.rs
├── subscription_activated.rs
├── subscription_changed.rs
├── billing_run_completed.rs
└── publication_binding.rs
```

Invoicing shall define its domain events but shall not implement another general-purpose event bus.

### 52\. Queries

```text
src/queries/
├── mod.rs
├── customer_lookup.rs
├── invoice_lookup.rs
├── invoice_number_lookup.rs
├── document_search.rs
├── customer_invoice_history.rs
├── outstanding_invoices.rs
├── overdue_invoices.rs
├── payment_allocations.rs
├── subscription_lookup.rs
├── billing_history.rs
├── historical_document.rs
├── pagination_binding.rs
└── streaming_query.rs
```

All existing fixed 500-record lookups shall be replaced with appropriately indexed and scoped query contracts.

### 53\. Commercial reports

```text
src/reports/
├── mod.rs
├── invoice_register.rs
├── customer_billing_statement.rs
├── outstanding_invoice_report.rs
├── overdue_invoice_report.rs
├── invoice_aging_report.rs
├── discount_report.rs
├── credit_note_register.rs
├── debit_note_register.rs
├── subscription_billing_report.rs
├── recurring_billing_report.rs
├── usage_billing_report.rs
├── collection_report.rs
├── dispute_report.rs
└── billing_reconciliation_report.rs
```

These are operational commercial reports.

The crate shall not duplicate financial statements, profitability analysis, general-ledger reports or authoritative accounting receivable reports.

### PART XXIV — IMPORT, EXPORT AND MIGRATION

### 54\. Invoice migration

```text
src/import/
├── mod.rs
├── import_request.rs
├── source_mapping.rs
├── customer_mapping.rs
├── invoice_mapping.rs
├── line_mapping.rs
├── monetary_mapping.rs
├── tax_evidence_mapping.rs
├── payment_mapping.rs
├── document_extraction_binding.rs
├── duplicate_detection.rs
├── import_preview.rs
├── import_validation.rs
├── import_execution.rs
└── import_reconciliation.rs
```

Users shall be able to migrate invoices from existing accounting systems, spreadsheets, electronic documents and physical paper invoices.

Multimodal owns OCR and document extraction.

Invoicing validates and interprets the resulting commercial information.

### 55\. Export

```text
src/export/
├── mod.rs
├── export_request.rs
├── export_scope.rs
├── invoice_export.rs
├── customer_export.rs
├── settlement_export.rs
├── subscription_export.rs
├── structured_document_export.rs
├── historical_export.rs
├── redaction_binding.rs
└── export_receipt.rs
```

Export must preserve monetary accuracy, document identity, historical references and applicable privacy restrictions.

### PART XXV — SCALABILITY AND RESOURCE MANAGEMENT

### 56\. Large-scale workloads

```text
src/workloads/
├── mod.rs
├── workload_descriptor.rs
├── bulk_invoice_generation.rs
├── bulk_customer_import.rs
├── bulk_invoice_import.rs
├── recurring_billing_workload.rs
├── usage_billing_workload.rs
├── bulk_settlement_allocation.rs
├── commercial_report_workload.rs
├── partitioning_contract.rs
├── streaming_contract.rs
├── cancellation_contract.rs
├── checkpoint_binding.rs
└── resource_requirements.rs
```

### Deployment and scalability targets

Individual

Single invoices on an offline mobile device

Small business

Customer billing and recurring subscriptions

Enterprise

Concurrent multi-department billing

Government

Large-scale public and institutional billing

Federated infrastructure

Independent organisations across distributed installations

There shall be no arbitrary hardcoded architectural limit on customers, invoices, invoice lines, subscriptions, billing periods, currencies or organisations.

Actual resource consumption must remain bounded by configurable runtime and storage budgets.

### PART XXVI — CONFIGURATION AND POLICIES

### 57\. Policy engine

```text
src/policies/
├── mod.rs
├── invoicing_policy.rs
├── policy_registry.rs
├── policy_version.rs
├── policy_resolution.rs
├── policy_validation.rs
│
├── commercial/
│   ├── mod.rs
│   ├── pricing_policy.rs
│   ├── discount_policy.rs
│   ├── charge_policy.rs
│   ├── payment_terms_policy.rs
│   └── adjustment_policy.rs
│
├── issuance/
│   ├── mod.rs
│   ├── approval_policy.rs
│   ├── numbering_policy.rs
│   ├── issuance_policy.rs
│   └── cancellation_policy.rs
│
├── billing/
│   ├── mod.rs
│   ├── recurrence_policy.rs
│   ├── proration_policy.rs
│   ├── aggregation_policy.rs
│   └── subscription_policy.rs
│
└── settlement/
    ├── mod.rs
    ├── allocation_policy.rs
    ├── overpayment_policy.rs
    ├── collection_policy.rs
    └── reconciliation_policy.rs
```

Policies shall be versioned, effective-dated, scoped and validated before activation.

The same core shall support different industries and jurisdictions without rewriting the invoicing engine.

### PART XXVII — MACHINE-READABLE CONTRACTS

### 58\. Contract directory

```text
invoicing/contracts/
├── customer.schema.json
├── billing-profile.schema.json
├── invoice.schema.json
├── invoice-line.schema.json
├── invoice-total.schema.json
├── invoice-number.schema.json
├── invoice-state.schema.json
├── quotation.schema.json
├── proforma.schema.json
├── credit-note.schema.json
├── debit-note.schema.json
├── price-definition.schema.json
├── discount-rule.schema.json
├── applied-discount.schema.json
├── commercial-charge.schema.json
├── billing-contract.schema.json
├── billing-period.schema.json
├── billing-run.schema.json
├── subscription-plan.schema.json
├── subscription.schema.json
├── proration-result.schema.json
├── usage-event.schema.json
├── milestone-billing.schema.json
├── payment-terms.schema.json
├── settlement.schema.json
├── payment-allocation.schema.json
├── commercial-adjustment.schema.json
├── electronic-invoice.schema.json
├── regulatory-result.schema.json
├── invoice-dispute.schema.json
├── accounting-binding.schema.json
├── operation-outcome.schema.json
└── invoicing-event.schema.json
```

Every contract shall define validation, monetary representation, scope, versioning, provenance, failure semantics and compatibility.

### PART XXVIII — EXISTING CODE MIGRATION

### 59\. Migration mapping

| Existing code             | Proposed destination                       |
| ------------------------- | ------------------------------------------ |
| CUSTOMER                  | customers/                                 |
| INVOICE                   | invoices/                                  |
| PAYMENT                   | settlement/                                |
| DISCOUNT_RULE             | discounts/                                 |
| PLAN                      | subscriptions/plans/                       |
| SUBSCRIPTION              | subscriptions/                             |
| create_invoice_customer() | customers/registration/                    |
| create_invoice()          | invoices/creation/                         |
| update_invoice()          | Invoice lifecycle and adjustment contracts |
| delete_invoice()          | Draft deletion or authorised cancellation  |
| record_invoice_payment()  | Settlement recording and allocation        |
| lines_total()             | invoices/totals/                           |
| check_total()             | invoices/validation/                       |
| apply_for()               | discounts/evaluation/                      |
| quote_discounts()         | discounts/evaluation/discount_quote.rs     |
| create_plan()             | subscriptions/plans/                       |
| subscribe()               | subscriptions/lifecycle/                   |
| preview_upgrade()         | Subscription changes and proration         |
| TIER_PRICES               | Versioned plan pricing                     |
| Fixed 500-record queries  | queries/ and storage query contracts       |

### 60\. Migration subsystem

```text
src/migration/
├── mod.rs
├── legacy_customer.rs
├── legacy_invoice.rs
├── legacy_invoice_status.rs
├── legacy_invoice_line.rs
├── legacy_discount_rule.rs
├── legacy_payment.rs
├── legacy_plan.rs
├── legacy_subscription.rs
├── legacy_tier_price.rs
├── legacy_monetary_value.rs
├── historical_document_snapshot.rs
├── settlement_reconciliation.rs
├── accounting_reference_recovery.rs
├── migration_validation.rs
└── migration_receipt.rs
```

Historical invoice values must not be silently recalculated using new pricing, rounding or taxation policies.

### 61\. Backward compatibility

```text
src/compatibility/
├── mod.rs
├── legacy_invoice_exports.rs
├── legacy_discount_exports.rs
├── legacy_billing_exports.rs
├── legacy_customer_commands.rs
├── legacy_invoice_commands.rs
├── legacy_payment_commands.rs
├── legacy_subscription_commands.rs
├── legacy_service_routes.rs
├── legacy_wire_responses.rs
├── contract_version.rs
├── deprecation.rs
└── compatibility_validation.rs
```

Existing routes such as `/invoices`, `/customers` and `/invoices/discounts` must be reconciled with their actual API consumers before migration.

There shall be no permanent second invoicing implementation.

### PART XXIX — TESTING AND PRODUCTION VERIFICATION

### 62\. Test architecture

```text
invoicing/tests/
├── conformance/
├── integration/
├── customers/
├── invoices/
├── numbering/
├── documents/
├── pricing/
├── discounts/
├── charges/
├── monetary/
├── billing/
├── subscriptions/
├── recurring/
├── usage_billing/
├── milestone_billing/
├── payment_terms/
├── settlement/
├── adjustments/
├── taxation/
├── regulatory/
├── e_invoicing/
├── delivery/
├── collections/
├── disputes/
├── accounting/
├── security/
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

### 63\. Benchmarks

```text
invoicing/benches/
├── customer_lookup.rs
├── invoice_creation.rs
├── invoice_calculation.rs
├── invoice_numbering.rs
├── discount_evaluation.rs
├── pricing_evaluation.rs
├── billing_generation.rs
├── subscription_proration.rs
├── usage_aggregation.rs
├── payment_allocation.rs
├── bulk_import.rs
├── commercial_queries.rs
├── concurrent_issuance.rs
└── distributed_billing.rs
```

### 64\. Mandatory acceptance criteria

| Scenario                       | Required outcome                                          |
| ------------------------------ | --------------------------------------------------------- |
| Duplicate customer identifier  | Refused within applicable scope                           |
| Duplicate invoice number       | Refused or explicitly reconciled                          |
| Unknown customer               | Invoice issuance prevented                                |
| Invalid invoice total          | Rejected or explicitly reconciled                         |
| Different currency precision   | Correct monetary rounding                                 |
| Invalid exchange rate          | Rejected                                                  |
| Missing monetary value         | Not silently converted to zero                            |
| Multiple discount rules        | Deterministic application                                 |
| Expired discount               | Not applied                                               |
| Historical discount change     | Existing issued invoice preserved                         |
| Repeated invoice generation    | No duplicate commercial charge                            |
| Concurrent payments            | No lost allocation                                        |
| Interrupted payment recording  | Safe recovery                                             |
| Excessive credit note          | Refused unless explicitly authorised by applicable policy |
| Repeated recurring billing run | No duplicate billing occurrence                           |
| Subscription upgrade           | Actual plan-based quotation                               |
| Calendar month billing         | Correct calendar period                                   |
| Unknown accounting outcome     | Explicit pending or reconciliation state                  |
| Cross-Book access              | Rejected                                                  |
| Offline invoice issuance       | Applicable authority and policy preserved                 |
| Regulatory clearance failure   | No false clearance claim                                  |
| Power loss                     | Committed documents recoverable                           |
| Large dataset                  | No arbitrary 500-record truncation                        |
| Legacy invoice migration       | Historical totals preserved                               |
| Ledger integration             | No independent ledger posting path                        |
| Safe Rust                      | No unsafe code                                            |

### PART XXX — DOCUMENTATION AND IMPLEMENTATION

### 65\. Documentation structure

```text
invoicing/docs/
├── architecture/
│   ├── overview.md
│   ├── domain-boundaries.md
│   ├── commercial-document-model.md
│   ├── monetary-model.md
│   ├── invoice-lifecycle.md
│   ├── numbering-model.md
│   ├── billing-model.md
│   ├── settlement-model.md
│   ├── accounting-integration.md
│   ├── security-model.md
│   ├── concurrency-model.md
│   ├── offline-model.md
│   └── distributed-model.md
├── subsystems/
├── contracts/
├── files/
├── policies/
├── standards/
├── migration/
├── operations/
└── verification/
```

### 66\. Independent file design contracts

Every implementation file shall have an independent design contract containing:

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
COMMERCIAL_INVARIANTS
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

The final format shall be reconciled with the repository's applicable governance documents.

### 67\. Implementation sequence

* Repository reconciliation — Inspect API consumers, database contracts, Accounting, Monetization, Taxation and neighbouring components.

* Foundation — Establish typed commercial document, customer and monetary contracts.

* Existing invoice correction — Address fixed query limits, numbering races, document mutation and settlement consistency.

* Commercial documents — Implement quotations, invoice lifecycle and adjustment documents.

* Pricing and discounts — Expand configurable and reproducible commercial calculations.

* Billing engine — Implement calendar-aware billing, subscription plans, recurrence and proration.

* Advanced billing — Implement usage, milestone, installment and hybrid billing.

* Settlement — Implement payment allocation, reconciliation and commercial adjustments.

* Accounting integration — Verify continuous end-to-end recognition through the existing ledger route.

* Electronic invoicing — Implement standards interoperability and regulatory bindings.

* Security and privacy — Verify scope, authorisation, approvals and sensitive information handling.

* Offline and distributed operation — Verify numbering, billing authority and reconciliation.

* Resilience and scalability — Verify concurrency, interruption recovery and resource-aware workloads.

* Migration and production assurance — Preserve existing records and execute complete conformance tests.

### PART XXXI — CONSOLIDATED TARGET STRUCTURE

### 68\. Complete crate overview

```text
rust/crates/domains/invoicing/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── INVOICING-DESIGN.md
├── CHANGELOG.md
├── contracts/
├── schemas/
├── policies/
├── standards/
├── templates/
├── docs/
├── src/
│   ├── lib.rs
│   ├── error.rs
│   ├── result.rs
│   ├── foundation/
│   ├── model/
│   ├── contracts/
│   ├── customers/
│   ├── invoices/
│   ├── documents/
│   ├── numbering/
│   ├── pricing/
│   ├── discounts/
│   ├── charges/
│   ├── monetary/
│   ├── billing/
│   ├── subscriptions/
│   ├── recurring/
│   ├── usage_billing/
│   ├── milestone_billing/
│   ├── billing_models/
│   ├── agreements/
│   ├── payment_terms/
│   ├── settlement/
│   ├── adjustments/
│   ├── taxation/
│   ├── regulatory/
│   ├── e_invoicing/
│   ├── presentation/
│   ├── delivery/
│   ├── collections/
│   ├── disputes/
│   ├── offline/
│   ├── distributed/
│   ├── concurrency/
│   ├── recovery/
│   ├── security/
│   ├── fraud_evidence/
│   ├── accounting/
│   ├── integration/
│   ├── events/
│   ├── queries/
│   ├── reports/
│   ├── import/
│   ├── export/
│   ├── workloads/
│   ├── policies/
│   ├── migration/
│   └── compatibility/
├── tests/
├── benches/
└── examples/
```

These modules shall have single authoritative responsibilities. For example, the credit note document model belongs in `documents/adjustments/`, while its issuance workflow belongs in `adjustments/credit_notes/`. They must not become competing implementations.

### 69\. Ultimate characteristics

Globally applicable

Exact monetary arithmetic

Multi-currency

Multi-jurisdiction

Multi-organisation

Multi-Book

Offline-first

Self-hostable

Distributed

Federated

Concurrent

Resilient

Recoverable

Deterministic

Idempotent

Auditable

Historically reproducible

Configurable

Extensible

Interoperable

Resource-aware

Privacy-first

Secure by design

Database-neutral

Continuous accounting

Electronic invoicing

Usage-based billing

Recurring billing

Backward-compatible

Safe Rust

These are target characteristics, not claims about the current implementation.

### PART XXXII — FINAL ASSESSMENT

### 70\. Repository verification status

| Requirement                                  | Status        |
| -------------------------------------------- | ------------- |
| Existing invoicing directory                 | Verified      |
| Existing package manifest                    | Verified      |
| Existing public modules                      | Verified      |
| Existing source retrieved                    | Completed     |
| Existing functions and documented behaviours | Inspected     |
| Existing monetary and query limitations      | Identified    |
| Existing ledger boundary                     | Verified      |
| Expanded commercial architecture             | Specified     |
| Subscription billing architecture            | Specified     |
| Distributed and offline architecture         | Specified     |
| Concurrency and resilience                   | Specified     |
| Electronic invoicing                         | Specified     |
| Complete cross-crate reconciliation          | Outstanding   |
| Independent per-file design contracts        | Outstanding   |
| Implementation                               | Not performed |
| Compilation and testing                      | Not performed |
| D4 certification                             | Outstanding   |

### 71\. Architectural conclusion

Vimbai Invoicing should become a universal commercial billing engine, not merely a feature for generating printable invoices.

It should be capable of supporting a street vendor, a household, a telecommunications company, a construction organisation, a multinational enterprise, a government institution or a global subscription-based service.

Its fundamental responsibilities must remain distinct:

| Question                                      | Responsible component |
| --------------------------------------------- | --------------------- |
| What should the customer be charged?          | Invoicing             |
| What taxes apply?                             | Taxation              |
| What did the goods or services cost?          | Costing               |
| Has money actually been transferred?          | Payments              |
| How should the transaction be recognised?     | Accounting            |
| How is the financial transaction preserved?   | Ledger Core           |
| What does Vimbai charge for its own services? | Monetization          |

Invoicing owns commercial billing obligations. Accounting owns financial recognition. Ledger Core owns financial transaction integrity.



## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 092 implementation handoff reconciliation.** Preserve legacy paid response while distinguishing it from a verified durable receivable application. See [operation contracts](../../../../review/BATCH-092-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-092-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 075 implementation handoff reconciliation.** Generate only scoped USD14 draft basis for seven qualified units at approved terms; no invoice issue from proof alone. See [operation contracts](../../../../review/BATCH-075-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-075-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 068 implementation handoff reconciliation.** Recurring generation creates one immutable basis per draft slot, while issue and assigned invoice number require separate owner admission. See [operation contracts](../../../../review/BATCH-068-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-068-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 067 implementation handoff reconciliation.** The original issued face amount is immutable; apply a verified advance to a separately eligible AR item without reducing invoice face or issuing another payment. See [operation contracts](../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 060 implementation handoff reconciliation.** Keep pinned subscription billing DTOs and previews as compatibility surfaces; a locally stored active label is not evidence of provider payment or managed feature grant. See [operation contracts](../../../../review/BATCH-060-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-060-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** Keep the issued invoice currency, amount and version immutable; qualifying application is a separately traceable AR event. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** Tender coverage alone does not issue a document or qualify collection/receivable change. Preserve original sale/invoice gross independently from fee. See [operation contracts](../../../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** Distinguish issued source quantity and eligible invoice draft. Proposed immutable issuance with exact scope does not alter independently characterized legacy document statuses. See [operation contracts](../../../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** When representing supplier bill evidence, retain original issuer/scope/number and revisions without remapping acceptance to customer invoice issuance. See [operation contracts](../../../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Retain pinned legacy void and status interfaces. Proposed immutable issued notes are independently authorized and source-linked, not cash settlement. See [operation contracts](../../../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 113 reconciliation.** Issuance, exact revised discounts, receipt application and customer obligation proof are separate and versioned. See [depth review](../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md).


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns immutable invoice editions, quote decisions and commercial corrections.

# Does not own

This file does not own adjacent domain decisions or independent ledger commitment.

# Invariants

Observed pinned source `rust/crates/domains/invoicing/src/invoices.rs:343` (`pub fn invoices(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Value, StoreError> {`): The module exposes a scoped invoice listing separately from invoice customer and payment operations.

Revision 57 source observation at 2187ba166dcc (blob bccf83ffdc8073b03528ebdbe51f3f504e1ddd40): The design lists explicit numbering, issuance, settlement and commercial ownership.

Proposed qualified behavior: Freeze issued bytes and exact totals; correction is a related document, not a mutable issued record; accounting/posting and settlement have independent receipts.

Revision 47 source observation at 2187ba166dcc (blob bccf83ffdc8073b03528ebdbe51f3f504e1ddd40): Compiled invoices and discounts are separate modules.

Proposed protected behavior: Freeze issued line and tax calculation; corrections append linked credit/debit, never rewrite an accepted invoice.

Revision 24 source observation at 2187ba166dcc (blob bccf83ffdc8073b03528ebdbe51f3f504e1ddd40): The compatibility API accepts edits and deletion as well as payment markers; those operations do not prove issue, supersession, collection or a journal.

Proposed protected behavior: Keep drafts editable under revision checks. Issue commits an immutable edition under a scoped numbering series; send, accounting and collection have separate receipts. Change a previously issued amount by separately authorized credit, replacement or additional charge, never by rewriting the original.

Keep existing compatibility data and distinguish actual observations from proposed effects.

Reconciliation rule: Require list result metadata to preserve historical invoice edition and source identity and independently indicate whether each record's issue and settlement evidence exists.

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

Protected representation: Store source sale identity, issuer scope, qualified quote and tax rule cuts, document currency and immutable edition fingerprint.

Keep exact Money, scoped IDs and versioned receipt types.

# Testing

File-specific proposed acceptance (NotRun): List two synthetic invoices with equal amount and distinct IDs, one draft and one issued by an independently recorded owner effect; retain their respective identities and statuses without inferring settlement.

Proposed acceptance IDs IRX01, IRX06, IRX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OS05, OS07, OS10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IC01, IC02, IC03, IC04, IC05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Preserve existing compatibility tests; new readiness cases are NotRun.


---

[Original pinned companion retained verbatim above.]
## Revision 24: invoice edition to verified balance

| Record | Required authority and key |
|---|---|
| Quote | Invoicing freezes Book, customer, price version, ordered discount result and independently qualified tax evidence for each line. |
| Invoice edition | Invoicing commits immutable edition and issue receipt under (Book, issuer, numbering series, number). Request identity binds the exact edition fingerprint. |
| Credit edition | Invoicing authorizes a new edition against original document and eligible line quantities; no change to original issued bytes. Accounting separately determines any booked adjustment. |
| Receipt observation | Payments records independently verified external evidence. It does not move funds or allocate a receivable. |
| Application | Receivables verifies scope, currency, exact remaining capacity and revision for both the receivable and source; Accounting separately resolves the journal treatment. |
| Durable postings | Ledger Services verifies original committed receipt. Delivery, return-to-stock, and external refund each have independent owners. |

1. Keep Draft editable with expected revision. To issue, verify live issuer
   authority and the approved exact quote, then commit sequence claim and
   immutable edition together. No placeholder invoice number qualifies.
   An authorized reprint returns the original edition, not a new issue.
2. Maintain one return or credit record per authorized correction. Verify
   remaining eligible quantities and amounts under the original line IDs.
   A previously paid invoice may produce an unapplied customer credit or
   refund liability after Accounting treatment; credit does not send money.
3. Compute outstanding from recognized principal less recognized credits,
   applied receipts and approved write-offs at the selected cut. Allowance
   is excluded from customer balance. An apparent negative result triggers
   distinct verified unapplied credit/overpayment handling, not a negative
   collectible. Validate cash already recorded before composing a receipt
   treatment, so an allocation cannot count cash a second time.
4. Execute qualified application with a durable compare-and-set over source
   capacity and collectible balance and a stable operation ID. If both cannot
   be checked, fail closed for protected application. Same key and same
   semantic digest return the original safe projection; different digest
   conflicts. After a lost reply do owner lookup before retry. Missing invoice
   totals do not imply the payment row was never stored.
5. A reconciled report requires qualified independent subsidiary and ledger
   cuts, exact currency, line-level trace and complete coverage. Replaying
   the same movement list twice does not independently corroborate anything.
   Preserve legacy response fields as compatibility views. Migrate prior
   credits, invoices and receipts using scoped original identities, and hold
   conflicting or missing mappings instead of merging by amount or name.


## Revision 57 implementation contract: immutable issuance, independent settlement and capped allocation

This qualified path is proposed. The old create/payment/status and display shapes stay available on the compatibility profile and must not be promoted to new proof. In particular the legacy invoice payment writes a payment record and then updates the invoice, returning journal_posted false. The qualified path must close that partial-effect gap without changing what an old caller means by recorded.

### Typed handoffs and effects

- IssuedEdition: tenant, Book, issuer/party, document kind, issuer-scoped series/number, draft revision, content digest, exact original currency/lines/totals, versioned rounding/tax inputs, issue period and issuance receipt. Document byte identity isn't recognition, dispatch, settlement or Ledger posting.
- ExternalObservation: public issuer class, scoped provider account/transaction ID, event digest and revision, direction, amount and currency, value date, permitted evidence reference and verification state. Expected provider net is an expectation plus matching basis, not a bank credit. No payment instruction, custody or transfer belongs to Vimbai.
- Application: scope, original operation ID/digest, expected open-item and receipt revisions, exact positive allocation, evidence IDs, and quote and rounding provenance only when currencies differ. Use authorized receipt and open item from same permitted scope and corresponding direction. Partition one receipt without exceeding receipt remainder or amount due; represent surplus separately instead of allowing negative balances. A write-off / adjustment carries Accounting approval and independent Ledger evidence, not settlement.
- Durable receipt returns scoped resulting item/residual revisions and exact applied amount. A possible commit without reply returns Unknown and resolves by original operation identity and digest. A retry under a different payload with the same key is conflict, not a second effect. Distinguish posting receipt, when applicable, from application receipt.

### Ordering and compatibility

1. Authorize and fetch the qualified draft revision, issuer and active period. Hold invoice numbers under stable operation identity; verify approval/revision at the commit barrier. Persist immutable bytes reference and issue record with original receipt atomically; materializing bytes and approval are distinct if staged. Corrections and voids create linked history, never substitute original bytes. Fences cover scoped idempotency, numbering and active period without holding transaction locks during remote waits.
2. Ingest provider and bank observations independently, preserving identity and immutable versions. A stale, mismatched, duplicated or unqualified receipt cannot apply. Provider gross USD 12 and confirmed fee USD 0.50 yield expected USD 11.50 only. Require separately matching authorized bank evidence before showing verified net.
3. Use Safe Rust and deterministic key ordering under a scoped transactional writer; revalidate both remainders at this boundary. Commit application and projected changes atomically or retain a single durable pending obligation with the same identity and later reconcile it. Unknown result is never displayed as Paid or automatically retried with a different ID. Invoice USD 100 plus externally verified USD 30 remains USD 100 owed until a USD 30 application makes USD 70; independent Ledger receipt verifies posting, not arithmetic. Credit note, external refund, returning goods and posting have separate owners and effects.
4. Recurring draft identity is schedule ID, approved revision and logical local period. Store calendar/time-zone version and catch up each missed slot once. Schedule runs never issue invoices, create automatic fees or charge a payment provider.
5. Migration reconciles exact original document versions, provider identities, balances and linkage. Equal totals cannot justify cutover across mislinked receipts. Old read history and owner authority remain until verified activation. Scope-bound report checkpoints require explicit source coverage and current disclosure grant before publication. Do not substitute zero for unseen data.

Use bounded cursors and explicit runtime budgets without semantic truncation. The IRX scenarios are **NotRun** until exact build, storage profile, authenticated evidence, and negative no-effect observations are recorded.

## Rev159: Invoicing file-level implementation readiness

The pinned map contains 907 Rust paths. This overlay adds the remaining 903 colocated contracts and preserves original source and design content. [Acceptance and compatibility](INVOICING-ACCEPTANCE-159.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.
