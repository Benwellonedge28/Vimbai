Worked for 1m 15s

### VIMBAI — Universal Sales Infrastructure

### Comprehensive design document for `domains/sales/`

| Document property       | Specification                                                                          |
| ----------------------- | -------------------------------------------------------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                                                                 |
| Target directory        | rust/crates/domains/sales/                                                             |
| Proposed package        | vimbai_service_sales                                                                   |
| Design document         | SALES-DESIGN.md                                                                        |
| Architectural layer     | Business domains                                                                       |
| Implementation language | Safe Rust                                                                              |
| Target design readiness | D4                                                                                     |
| Deployment              | Local, offline, self-hosted, cloud, distributed and federated                          |
| Operational scope       | Worldwide commercial sales                                                             |
| Architecture            | Modular, extensible, deterministic, concurrent, resilient and independently verifiable |

The Sales crate shall become Vimbai's authoritative business domain for managing the commercial lifecycle of selling goods, services, commodities, assets, subscriptions, contractual deliverables and other permitted commercial offerings.

It shall support everything from an individual selling a second-hand item to a multinational organisation processing millions of customer orders across multiple jurisdictions, currencies, distribution channels and operating environments.

Sales shall manage commercial transactions without becoming a second accounting engine, invoicing engine, inventory engine, receivables ledger or financial posting authority.

### PART I — REPOSITORY INSPECTION

### 1\. Verified repository state

I accessed the actual Vimbai repository through the Repository Manager and inspected all four pages of the domains directory inventory.

| Property                 | Verified result                          |
| ------------------------ | ---------------------------------------- |
| Inspected commit         | e28234d13f340b43ef2f07043ea9e4dae6c90300 |
| Domain directory entries | 327                                      |
| domains/sales/           | Not present                              |
| domains/procurement/     | Design document now present              |
| domains/catalogue/       | Design document present                  |
| domains/inventory/       | Design document present                  |
| domains/invoicing/       | Existing implementation and design       |
| domains/receivables/     | Existing implementation and design       |
| domains/accounting/      | Existing implementation and design       |
| domains/payments/        | Existing implementation and design       |
| domains/costing/         | Existing implementation and design       |

[View the repository at the inspected commit](https://github.com/Benwellonedge28/Vimbai/tree/e28234d13f340b43ef2f07043ea9e4dae6c90300/rust/crates/domains?utm_source=chatgpt.com).

Sales shall therefore be introduced as a new specialist domain while preserving and integrating the existing commercial and financial functionality.

### 2\. Existing sales-related repository structure

The following is a selected extract of verified existing files.

```text
rust/crates/domains/
├── accounting/
│   ├── ACCOUNTING-DESIGN.md
│   └── src/
│       ├── aged_receivables.rs
│       ├── bad_debts.rs
│       ├── bookkeeping.rs
│       ├── cashbook.rs
│       ├── document_currency.rs
│       ├── doubtful_debts.rs
│       ├── facts.rs
│       ├── ledger_book.rs
│       ├── revenue_recognition.rs
│       ├── subsidiary_journals.rs
│       └── trading_account.rs
├── catalogue/
│   └── CATALOGUE-DESIGN.md
├── inventory/
│   └── INVENTORY-DESIGN.md
├── invoicing/
│   ├── Cargo.toml
│   ├── INVOICING-DESIGN.md
│   └── src/
│       ├── billing.rs
│       ├── discounts.rs
│       ├── invoices.rs
│       └── lib.rs
├── receivables/
│   ├── Cargo.toml
│   ├── RECEIVABLES-DESIGN.md
│   └── src/
│       ├── bad_debts.rs
│       ├── doubtful.rs
│       ├── provision.rs
│       ├── rates.rs
│       ├── sales_ledger.rs
│       └── lib.rs
├── payments/
│   ├── PAYMENTS-DESIGN.md
│   └── src/
│       ├── pos.rs
│       └── lib.rs
├── costing/
│   └── src/
│       ├── cost_calculations.rs
│       ├── cvp.rs
│       └── price_reduction.rs
├── procurement/
│   └── PROCUREMENT-DESIGN.md
├── transport/
│   └── TRANSPORT-DESIGN.md
├── taxation/
├── budgeting/
├── workflow/
├── security/
├── reporting/
└── analytics/
```

The existence of these files establishes that Vimbai already contains important sales-related functionality. The new Sales crate must consolidate the missing commercial lifecycle without recreating those existing authorities.

### 3\. Existing implementation findings

I inspected the opening source sections of six relevant Rust implementations and four existing domain design documents.

### 3.1 Invoicing

Existing file: [`invoicing/src/invoices.rs`](https://github.com/Benwellonedge28/Vimbai/blob/e28234d13f340b43ef2f07043ea9e4dae6c90300/rust/crates/domains/invoicing/src/invoices.rs?utm_source=chatgpt.com).

The implementation already manages:

* Book-scoped customer records.

* Invoice creation and identification.

* Invoice payment records.

* Invoice totals and validation.

* Invoice lifecycle states.

The existing record kinds include `InvoiceCustomer`, `Invoice` and `InvoicePayment`.

Sales must not establish a second invoice register or independently maintain invoice settlement balances.

The existing one-cent invoice reconciliation tolerance must also be reconciled with Vimbai's exact monetary representation and applicable currency-specific rounding policies.

### 3.2 Discounts

Existing file: `invoicing/src/discounts.rs`.

The implementation supports fixed-amount and percentage discounts, customer-specific eligibility, mandatory and optional discounts, effective dates and sequential application of discount rules.

Sales shall consume authoritative discount results and preserve the accepted commercial offer.

It shall not introduce a competing discount calculation engine.

### 3.3 Subscription billing

Existing file: `invoicing/src/billing.rs`.

The implementation already manages commercial subscription plans, subscriptions and upgrade quotations.

However, its documented legacy behaviour includes:

| Existing behaviour                              | Required reconciliation                                             |
| ----------------------------------------------- | ------------------------------------------------------------------- |
| Four hardcoded tier prices                      | Use approved, versioned commercial plan prices                      |
| Fixed 30, 90 and 365-day billing periods        | Support applicable calendar-based and contractual billing schedules |
| Unknown tier price defaults to zero             | Require explicit validation                                         |
| Invalid period end can result in zero proration | Return a meaningful validation outcome                              |
| Fixed two-decimal output                        | Reconcile with authoritative monetary contracts                     |

These corrections belong to Invoicing.

Sales shall manage the commercial acquisition, acceptance and renewal opportunity associated with subscriptions, not duplicate their billing lifecycle.

### 3.4 Receivables and sales ledger

Existing file: [`receivables/src/sales_ledger.rs`](https://github.com/Benwellonedge28/Vimbai/blob/e28234d13f340b43ef2f07043ea9e4dae6c90300/rust/crates/domains/receivables/src/sales_ledger.rs?utm_source=chatgpt.com).

The existing implementation manages debtor transactions, replayed balances, control accounts and reconciliation.

Important integration risks include:

* Retrieval of debtor transactions with a fixed limit of 2,000.

* Unknown transaction types being accepted without affecting balances.

* Reconciliation using a tolerance below one cent.

* Refund movement semantics requiring verification against the underlying transaction.

These must be addressed within Receivables.

The new Sales crate shall not absorb or duplicate `sales_ledger.rs`.

Despite its name, that file belongs to the financial receivables authority, not the commercial sales lifecycle.

### 3.5 Revenue recognition

Existing file: [`accounting/src/revenue_recognition.rs`](https://github.com/Benwellonedge28/Vimbai/blob/e28234d13f340b43ef2f07043ea9e4dae6c90300/rust/crates/domains/accounting/src/revenue_recognition.rs?utm_source=chatgpt.com).

The implementation already supports customer contracts, performance obligations, standalone selling prices, revenue allocation and deferred revenue.

The source explicitly documents a legacy allocation behaviour under which allocated performance-obligation amounts need not sum to the total transaction price when standalone selling prices are incomplete.

It also documents a recognition path that debits Accounts Receivable and credits Sales.

Before comprehensive Sales integration, Accounting must reconcile these behaviours with applicable contract-asset, contract-liability, cash-sale and revenue-recognition requirements.

Sales shall provide commercial facts and fulfilment evidence. Accounting shall determine financial recognition.

### 3.6 Point-of-sale integration

Existing file: [`payments/src/pos.rs`](https://github.com/Benwellonedge28/Vimbai/blob/e28234d13f340b43ef2f07043ea9e4dae6c90300/rust/crates/domains/payments/src/pos.rs?utm_source=chatgpt.com).

The implementation already contains till registration, reported takings, transaction identifiers, sale and refund records, duplicate detection and synchronisation states.

The source also documents that:

* Device status changes are not validated.

* Inventory reconciliation always reports zero discrepancies without performing actual comparisons.

* Recorded takings do not themselves establish successful financial posting.

The Sales crate must integrate with this existing implementation rather than create another till registry or settlement infrastructure.

### 3.7 Catalogue and Inventory

The inspected Catalogue and Inventory design documents establish complementary responsibilities.

| Domain      | Responsibility                                                                         |
| ----------- | -------------------------------------------------------------------------------------- |
| Catalogue   | Defines products, services and commercial offerings                                    |
| Inventory   | Manages physical resources and stock movements                                         |
| Sales       | Manages customer demand, accepted offers, orders and commercial fulfilment obligations |
| Invoicing   | Manages billing and invoices                                                           |
| Receivables | Manages recognised customer obligations                                                |
| Accounting  | Determines financial recognition                                                       |
| Ledger Core | Preserves authoritative financial transactions                                         |

Catalogue and Inventory currently have design documents but no Rust implementations in their respective directories at the inspected commit. Their proposed capabilities must therefore be treated as integration requirements, not already operational services.

### PART II — UNIVERSAL SALES ARCHITECTURE

### 4\. Operational scope

Sales shall support formal and informal commercial activities across industries, organisational structures and economic environments.

| User or industry           | Sales capabilities                                   |
| -------------------------- | ---------------------------------------------------- |
| Individual                 | Occasional sales and personal asset disposals        |
| Household                  | Household goods and surplus produce sales            |
| Community                  | Collective commercial activities                     |
| Sole trader                | Everyday goods and services sales                    |
| Informal trader            | Simplified offline transactions                      |
| Street vendor              | Immediate sales and receipts                         |
| Retailer                   | Retail sales, baskets and returns                    |
| Wholesaler                 | Bulk orders and negotiated commercial terms          |
| Distributor                | Distribution agreements and customer orders          |
| Manufacturer               | Finished goods and made-to-order sales               |
| Farmer                     | Agricultural produce and livestock sales             |
| Transport operator         | Passenger and freight service sales                  |
| Construction company       | Contracted works and milestone sales                 |
| Professional services      | Consulting and contractual services                  |
| Hospitality                | Accommodation and associated services                |
| Restaurant                 | Food and beverage orders                             |
| Telecommunications         | Service packages and subscriptions                   |
| Mining company             | Commodity supply contracts                           |
| Educational institution    | Commercial educational services                      |
| Healthcare institution     | Commercial healthcare services                       |
| Government                 | Permitted commercial services and resource disposals |
| Cooperative                | Member and non-member commercial transactions        |
| Multinational organisation | International and multi-channel sales                |

Specialised operational activities shall remain with their appropriate domain authorities.

For example, Sales may record the commercial sale of a passenger journey, while Transport remains responsible for the journey itself.

### 5\. Complete commercial lifecycle

01

Customer enquiry

02

Identify commercial requirement

03

Select catalogue offering

04

Obtain applicable price and discount results

05

Prepare quotation or commercial offer

06

Negotiate applicable terms

07

Obtain customer acceptance

08

Create and authorise sales order

09

Verify credit and availability

10

Establish commercial commitment

11

Reserve applicable resources

12

Coordinate fulfilment

13

Record delivery or service performance

14

Obtain acceptance evidence

15

Request applicable invoicing

16

Submit financial recognition facts

17

Receive authoritative financial outcomes

18

Manage returns and after-sales obligations

19

Reconcile and close sales case

Not every sale requires every stage.

A street vendor selling one item shall be able to complete a transaction immediately. An international manufacturer shall be able to manage quotations, contractual approvals, production dependencies, delivery schedules and partial fulfilment.

### 6\. Supported sales models

| Sales model        | Description                                           |
| ------------------ | ----------------------------------------------------- |
| Immediate sale     | Commercial exchange completed immediately             |
| Cash sale          | Sale associated with immediate cash settlement        |
| Credit sale        | Sale subject to recognised customer obligations       |
| Retail sale        | Individual customer transactions                      |
| Wholesale sale     | Bulk commercial purchasing                            |
| Direct sale        | Seller-to-customer transaction                        |
| Online sale        | Orders received through digital channels              |
| Counter sale       | Physical point-of-sale transaction                    |
| Mobile sale        | Transactions performed on portable devices            |
| Field sale         | Transactions outside permanent premises               |
| Contract sale      | Sale governed by agreed contractual terms             |
| Subscription sale  | Recurring commercial service agreement                |
| Consignment sale   | Sale involving consigned resources                    |
| Commission sale    | Commercial transaction involving an agent             |
| Marketplace sale   | Sale involving multiple independent parties           |
| Auction sale       | Sale through approved competitive bidding             |
| Pre-order          | Order accepted before availability                    |
| Backorder          | Order awaiting fulfilment                             |
| Layaway            | Sale subject to an agreed reservation arrangement     |
| Instalment sale    | Sale associated with scheduled settlement obligations |
| Drop shipment      | Supplier fulfils an order directly                    |
| Intercompany sale  | Commercial transaction between related entities       |
| Export sale        | Cross-border commercial transaction                   |
| Project sale       | Commercial deliverables associated with a project     |
| Barter             | Exchange involving non-monetary consideration         |
| Made-to-order sale | Fulfilment dependent on production or preparation     |

The applicable commercial model shall determine the required evidence, lifecycle transitions and external authority interactions.

### PART III — RESPONSIBILITY BOUNDARIES

### 7\. Architectural model

Catalogue

Customer references

Inventory availability

Commercial policies

Costing results

Reference Data

### Sales

Enquiries · Quotations · Offers · Orders · Commercial commitments · Fulfilment · Returns

### Application orchestration

Coordinates independent domain authorities

Invoicing

Receivables

Accounting

Inventory

Taxation

Payments

Costing

Transport

### Ledger Core

Authoritative financial posting and integrity

This diagram represents logical business interactions, not permission for direct sibling-domain Rust imports.

### 8\. Authority matrix

| Component         | Authoritative responsibility                                |
| ----------------- | ----------------------------------------------------------- |
| Sales             | Commercial sales lifecycle                                  |
| Catalogue         | Product, service and offering definitions                   |
| Invoicing         | Billing, invoices and existing discount calculation         |
| Receivables       | Customer obligations, credit administration and collections |
| Inventory         | Physical stock, reservations and movements                  |
| Accounting        | Revenue recognition and financial treatment                 |
| Ledger Core       | Financial posting                                           |
| Ledger Services   | Ledger access and reconciliation                            |
| Payments          | Settlement operations and existing POS integration          |
| Costing           | Cost calculations, margins and cost allocation              |
| Taxation          | Tax determination                                           |
| Budgeting         | Financial budgets and forecasts                             |
| Procurement       | Acquisition of goods and services                           |
| Transport         | Transportation operations                                   |
| Assets            | Asset lifecycle and disposal accounting                     |
| Finance           | Financing and financial instruments                         |
| Risk              | Authoritative risk assessment                               |
| Compliance        | Regulatory compliance assessment                            |
| Audit             | Independent audit activities                                |
| Identity          | Authoritative identity                                      |
| Security          | Security policy and enforcement                             |
| Access Control    | RBAC and ABAC                                               |
| Workflow          | General workflow execution                                  |
| Automation        | General-purpose automation                                  |
| Intelligence      | General-purpose reasoning and recommendations               |
| Reporting         | General reporting infrastructure                            |
| Analytics         | General analytical calculations                             |
| Documents         | Document storage and lifecycle                              |
| Runtime           | Scheduling, execution and resource management               |
| Database adapters | Persistence and transaction mechanisms                      |
| Events            | Event transport                                             |
| Offline Sync      | Replication and synchronisation                             |
| Notifications     | Notification delivery                                       |
| Reference Data    | Versioned reference datasets                                |

### 9\. Responsibilities explicitly excluded

Sales shall never implement another:

* Financial ledger, accounting engine or revenue-recognition engine.

* Invoice register, subscription billing engine or debtor ledger.

* Product catalogue, inventory register or stock movement engine.

* Tax, discount, financial mathematics or costing engine.

* Settlement processor or money custody system.

* General-purpose customer identity, workflow or security engine.

* Database, synchronisation or distributed consensus infrastructure.

### PART IV — MASTER DIRECTORY STRUCTURE

### 10\. Complete proposed crate architecture

```text
rust/crates/domains/sales/
├── Cargo.toml
├── README.md
├── AGENTS.md
├── SALES-DESIGN.md
├── SALES-CONTRACT.md
├── RESPONSIBILITY-BOUNDARIES.md
├── AUTHORITY-MATRIX.md
├── DEPENDENCY-POLICY.md
├── DOMAIN-MODEL.md
├── LIFECYCLE.md
├── COMMERCIAL-POLICY.md
├── PRICING-POLICY.md
├── ORDER-POLICY.md
├── FULFILMENT-POLICY.md
├── RETURN-POLICY.md
├── APPROVAL-POLICY.md
├── OFFLINE-POLICY.md
├── CONCURRENCY-POLICY.md
├── SECURITY.md
├── PRIVACY.md
├── RECOVERY.md
├── INTEROPERABILITY.md
├── COMPATIBILITY.md
├── PERFORMANCE.md
├── VERIFICATION.md
├── IMPLEMENTATION-STATUS.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── foundation/
│   ├── context/
│   ├── policies/
│   ├── profiles/
│   ├── customers/
│   ├── enquiries/
│   ├── opportunities/
│   ├── planning/
│   ├── channels/
│   ├── quotations/
│   ├── offers/
│   ├── negotiations/
│   ├── pricing/
│   ├── promotions/
│   ├── baskets/
│   ├── agreements/
│   ├── orders/
│   ├── commitments/
│   ├── availability/
│   ├── execution/
│   ├── retail/
│   ├── wholesale/
│   ├── services/
│   ├── subscriptions/
│   ├── projects/
│   ├── consignment/
│   ├── commissions/
│   ├── auctions/
│   ├── marketplace/
│   ├── international/
│   ├── intercompany/
│   ├── non_monetary/
│   ├── fulfilment/
│   ├── delivery/
│   ├── acceptance/
│   ├── amendments/
│   ├── cancellations/
│   ├── returns/
│   ├── exchanges/
│   ├── warranties/
│   ├── after_sales/
│   ├── disputes/
│   ├── loyalty/
│   ├── commercial_terms/
│   ├── approvals/
│   ├── controls/
│   ├── lifecycle/
│   ├── evidence/
│   ├── integration/
│   ├── reconciliation/
│   ├── persistence/
│   ├── queries/
│   ├── projections/
│   ├── events/
│   ├── offline/
│   ├── synchronisation/
│   ├── concurrency/
│   ├── resilience/
│   ├── recovery/
│   ├── security/
│   ├── privacy/
│   ├── interoperability/
│   ├── migration/
│   ├── diagnostics/
│   ├── performance/
│   └── verification/
│
├── configuration/
├── schemas/
├── fixtures/
├── tests/
├── benches/
├── examples/
├── verification/
├── evidence/
└── docs/
```

All these directories are proposed. They shall be introduced incrementally with genuine implementations and documentation, not empty files created to simulate completeness.

### PART V — FOUNDATION

### 11\. Foundation directory

```text
src/foundation/
├── mod.rs
├── identifiers.rs
├── types.rs
├── errors.rs
├── outcomes.rs
├── invariants.rs
├── references.rs
├── revision.rs
├── monetary_inputs.rs
├── quantity_inputs.rs
├── temporal_inputs.rs
└── contracts/
    ├── mod.rs
    ├── command.rs
    ├── query.rs
    ├── repository.rs
    ├── operation.rs
    └── evidence.rs
```

Existing Common primitives shall be reused wherever applicable.

Sales must not introduce another monetary type, currency registry, calendar system or measurement infrastructure.

### 12\. Principal domain entities

| Entity                | Responsibility                               |
| --------------------- | -------------------------------------------- |
| SalesCase             | Complete commercial transaction lifecycle    |
| CustomerRelationship  | Sales-specific customer relationship         |
| SalesEnquiry          | Customer expression of interest              |
| SalesOpportunity      | Potential commercial transaction             |
| Quotation             | Versioned commercial quotation               |
| CommercialOffer       | Offer capable of customer acceptance         |
| PriceSnapshot         | Accepted authoritative pricing evidence      |
| SalesBasket           | Collection of intended purchases             |
| SalesAgreement        | Commercial agreement reference and lifecycle |
| SalesOrder            | Accepted commercial purchasing instruction   |
| SalesOrderLine        | Individual commercial obligation             |
| SalesCommitment       | Outstanding seller obligation                |
| AvailabilityReference | Authoritative resource availability evidence |
| FulfilmentSchedule    | Commercial delivery obligations              |
| DeliveryEvidence      | Confirmed delivery reference                 |
| AcceptanceDecision    | Customer acceptance or rejection             |
| SalesReturn           | Commercial return request and outcome        |
| ExchangeCase          | Linked return and replacement transaction    |
| WarrantyClaim         | Commercial warranty request                  |
| SalesDispute          | Commercial disagreement                      |
| SalesOutcome          | Verified operational result                  |

### PART VI — EXECUTION CONTEXT

### 13\. Context directory

```text
src/context/
├── mod.rs
├── sales_context.rs
├── book_context.rs
├── organisation_context.rs
├── branch_context.rs
├── department_context.rs
├── channel_context.rs
├── customer_context.rs
├── salesperson_context.rs
├── jurisdiction_context.rs
├── currency_context.rs
├── authority_context.rs
├── reference_snapshot.rs
└── validation.rs
```

Every operation shall have a verified, immutable execution context identifying its applicable Book, organisation, actor, authority, commercial channel, policy versions and reference data.

Concurrent transactions must never rely on a mutable global selected Book.

### PART VII — POLICIES AND PROFILES

### 14\. Policies directory

```text
src/policies/
├── mod.rs
├── policy.rs
├── policy_reference.rs
├── policy_version.rs
├── applicability.rs
├── sales_method.rs
├── customer_requirements.rs
├── pricing_requirements.rs
├── credit_requirements.rs
├── availability_requirements.rs
├── order_requirements.rs
├── fulfilment_requirements.rs
├── acceptance_requirements.rs
├── return_requirements.rs
├── warranty_requirements.rs
├── approval_requirements.rs
├── exceptions.rs
└── resolution.rs
```

### 15\. Profiles directory

```text
src/profiles/
├── mod.rs
├── profile.rs
├── registry.rs
├── configuration.rs
├── capability_requirements.rs
├── validation.rs
├── personal/
│   ├── mod.rs
│   └── occasional_sales.rs
├── household/
│   ├── mod.rs
│   └── household_sales.rs
├── community/
│   ├── mod.rs
│   └── collective_sales.rs
├── commercial/
│   ├── mod.rs
│   ├── informal_trader.rs
│   ├── sole_trader.rs
│   ├── small_business.rs
│   └── enterprise.rs
├── institutional/
│   ├── mod.rs
│   ├── nonprofit.rs
│   ├── government.rs
│   └── international.rs
└── extensible/
    ├── mod.rs
    └── profile_binding.rs
```

Profiles shall configure shared Sales functionality.

Adding another Book type, industry or sales model shall not require rewriting the entire Sales engine.

### PART VIII — CUSTOMER RELATIONSHIPS

### 16\. Customers directory

```text
src/customers/
├── mod.rs
├── customer_reference.rs
├── customer_relationship.rs
├── customer_status.rs
├── customer_segment.rs
├── commercial_preferences.rs
├── communication_preferences.rs
├── purchasing_history_reference.rs
├── preferred_terms.rs
├── customer_group.rs
├── account_reference.rs
├── eligibility_reference.rs
├── relationship_revision.rs
└── relationships/
    ├── mod.rs
    ├── individual_customer.rs
    ├── organisation_customer.rs
    ├── related_party_reference.rs
    ├── distributor_relationship.rs
    └── agent_relationship.rs
```

Sales shall own the commercial relationship, not the customer's authoritative legal identity.

The existing `InvoiceCustomer` records shall be reconciled through stable customer references. Sales must not independently register a second authoritative identity for the same customer.

Anonymous retail sales shall be supported where permitted by applicable requirements.

### 17\. Customer credit

Customer credit admission shall consume Receivables and Risk decisions.

Sales may request authorisation for a proposed commercial order but shall not calculate an independent authoritative credit balance, impairment allowance or credit exposure.

### PART IX — ENQUIRIES AND OPPORTUNITIES

### 18\. Enquiries directory

```text
src/enquiries/
├── mod.rs
├── enquiry.rs
├── enquiry_line.rs
├── customer_requirement.rs
├── product_requirement.rs
├── service_requirement.rs
├── delivery_requirement.rs
├── commercial_constraints.rs
├── response.rs
├── follow_up_reference.rs
├── conversion.rs
└── closure.rs
```

### 19\. Opportunities directory

```text
src/opportunities/
├── mod.rs
├── opportunity.rs
├── opportunity_stage.rs
├── expected_value.rs
├── expected_completion.rs
├── probability_input.rs
├── responsible_actor.rs
├── commercial_activity.rs
├── competing_offer_reference.rs
├── opportunity_revision.rs
├── conversion.rs
├── lost_reason.rs
└── closure.rs
```

These modules shall support sales-specific relationship management and opportunity tracking without establishing a second general-purpose CRM infrastructure.

An opportunity's estimated value must never be presented as recognised revenue.

### PART X — SALES PLANNING

### 20\. Planning directory

```text
src/planning/
├── mod.rs
├── sales_plan.rs
├── plan_line.rs
├── sales_target.rs
├── territory_target.rs
├── channel_target.rs
├── product_target.rs
├── salesperson_target.rs
├── demand_inputs.rs
├── seasonal_inputs.rs
├── capacity_reference.rs
├── forecast_reference.rs
├── budget_reference.rs
├── plan_revision.rs
└── performance_comparison.rs
```

Sales shall manage commercial targets and planning inputs.

Budgeting, Analytics and Intelligence shall remain responsible for their respective forecasting, statistical and analytical calculations.

### PART XI — SALES CHANNELS

### 21\. Channels directory

```text
src/channels/
├── mod.rs
├── channel.rs
├── channel_reference.rs
├── channel_configuration.rs
├── channel_capabilities.rs
├── channel_policy.rs
├── channel_order_reference.rs
├── channel_reconciliation.rs
├── physical/
│   ├── mod.rs
│   ├── retail_store.rs
│   ├── counter.rs
│   ├── field_sales.rs
│   └── mobile_vendor.rs
├── digital/
│   ├── mod.rs
│   ├── online_store.rs
│   ├── external_marketplace.rs
│   ├── messaging_order.rs
│   └── external_order_reference.rs
└── distribution/
    ├── mod.rs
    ├── distributor.rs
    ├── reseller.rs
    ├── agent.rs
    └── franchise.rs
```

All channels shall use the same authoritative Sales contracts.

A transaction originating from a physical shop, website, mobile application or external integration must not follow conflicting financial rules.

Channel transport, messaging and external platform connectors remain with the appropriate platform integrations.

### PART XII — QUOTATIONS AND OFFERS

### 22\. Quotations directory

```text
src/quotations/
├── mod.rs
├── quotation.rs
├── quotation_line.rs
├── quotation_revision.rs
├── creation.rs
├── amendment.rs
├── price_snapshot.rs
├── quantity_snapshot.rs
├── tax_reference.rs
├── discount_reference.rs
├── delivery_terms.rs
├── validity_period.rs
├── submission.rs
├── customer_response.rs
├── acceptance.rs
├── rejection.rs
├── expiry.rs
├── conversion.rs
└── validation.rs
```

### 23\. Offers directory

```text
src/offers/
├── mod.rs
├── commercial_offer.rs
├── offer_line.rs
├── offer_version.rs
├── offer_conditions.rs
├── conditional_offer.rs
├── alternative_offer.rs
├── bundled_offer_reference.rs
├── quantity_offer.rs
├── offer_validity.rs
├── offer_acceptance.rs
├── offer_withdrawal.rs
└── conversion.rs
```

### 24\. Quotation lifecycle

Draft quotation

Validated and issued

Customer response

Accepted

Rejected

Expired

An accepted quotation may be converted into a sales order or commercial agreement after applicable controls are satisfied.

Accepted commercial terms must preserve their original version even if catalogue prices subsequently change.

### PART XIII — NEGOTIATIONS

### 25\. Negotiations directory

```text
src/negotiations/
├── mod.rs
├── negotiation.rs
├── negotiation_round.rs
├── participant_reference.rs
├── proposal.rs
├── counterproposal.rs
├── concession.rs
├── commercial_exception.rs
├── revised_offer.rs
├── approval_reference.rs
├── negotiation_record.rs
└── conclusion.rs
```

Negotiated commercial exceptions must remain traceable and subject to applicable approval requirements.

An employee must not be able to bypass approved pricing or commercial authority merely by entering a manually negotiated price.

### PART XIV — PRICING AND PROMOTIONS

### 26\. Pricing directory

```text
src/pricing/
├── mod.rs
├── price_request.rs
├── price_reference.rs
├── price_snapshot.rs
├── price_validity.rs
├── customer_price_reference.rs
├── channel_price_reference.rs
├── quantity_price_reference.rs
├── contract_price_reference.rs
├── negotiated_price_reference.rs
├── currency_price_reference.rs
├── price_override_request.rs
├── price_override_evidence.rs
├── cost_reference.rs
├── margin_reference.rs
├── tax_reference.rs
└── validation.rs
```

Sales shall preserve the commercial price accepted by the parties.

Catalogue shall retain offering price definitions according to its reconciled contracts. Invoicing shall retain authoritative discount calculation. Costing shall retain authoritative cost and margin calculations.

### 27\. Promotions directory

```text
src/promotions/
├── mod.rs
├── promotion_reference.rs
├── campaign_reference.rs
├── promotion_eligibility.rs
├── coupon_reference.rs
├── voucher_reference.rs
├── redemption_request.rs
├── redemption_evidence.rs
├── bundle_reference.rs
├── discount_result_reference.rs
├── promotion_allocation_reference.rs
└── reconciliation.rs
```

Sales owns the association between a commercial transaction and an applied promotion, not another independent promotion arithmetic engine.

### 28\. Illustrative commercial transaction

### Illustrative sales quotation

Hypothetical tax-exclusive pricing with one percentage discount.

Quantity

10 units

Unit price ($)

Discount

5%

Illustrative tax rate

15%

Gross commercial value

$200.00

Discount

−$10.00

Net commercial value

$190.00

Illustrative tax

$28.50

### Total quotation

### $218.50

Production calculations shall use authoritative exact monetary primitives, applicable discount rules and Taxation results.

### PART XV — SALES BASKETS

### 29\. Baskets directory

```text
src/baskets/
├── mod.rs
├── basket.rs
├── basket_line.rs
├── basket_revision.rs
├── add_item.rs
├── remove_item.rs
├── change_quantity.rs
├── customer_assignment.rs
├── offering_reference.rs
├── bundle_reference.rs
├── price_refresh.rs
├── discount_reference.rs
├── availability_reference.rs
├── suspend.rs
├── resume.rs
├── abandonment.rs
├── checkout_request.rs
├── checkout_validation.rs
└── conversion.rs
```

A basket is a commercial intention, not a financial transaction.

Creating, modifying or abandoning a basket shall not automatically create financial postings or permanent inventory movements.

Any temporary stock reservation shall be requested from Inventory under applicable reservation policies.

### PART XVI — SALES AGREEMENTS

### 30\. Agreements directory

```text
src/agreements/
├── mod.rs
├── agreement.rs
├── agreement_reference.rs
├── agreement_version.rs
├── parties.rs
├── commercial_terms.rs
├── obligations.rs
├── deliverables.rs
├── milestones.rs
├── quantity_commitment.rs
├── service_level_reference.rs
├── agreement_variation.rs
├── renewal.rs
├── extension.rs
├── suspension.rs
├── termination.rs
├── expiry.rs
├── closure.rs
├── frameworks/
│   ├── mod.rs
│   ├── framework_agreement.rs
│   ├── release_order.rs
│   └── remaining_capacity.rs
└── recurring/
    ├── mod.rs
    ├── recurring_agreement.rs
    ├── renewal_opportunity.rs
    └── billing_reference.rs
```

Sales shall manage commercial agreement execution.

Common Contracts shall retain shared contractual semantics, Documents shall retain authoritative documents, and Accounting shall retain financial performance-obligation allocation.

### PART XVII — SALES ORDERS

### 31\. Orders directory

```text
src/orders/
├── mod.rs
├── sales_order.rs
├── order_line.rs
├── order_revision.rs
├── creation.rs
├── numbering.rs
├── validation.rs
├── submission.rs
├── confirmation.rs
├── customer_acknowledgement.rs
├── approval_reference.rs
├── credit_reference.rs
├── availability_reference.rs
├── fulfilment_reference.rs
├── invoice_reference.rs
├── settlement_reference.rs
├── suspension.rs
├── reopening.rs
├── closure.rs
├── status.rs
│
├── schedules/
│   ├── mod.rs
│   ├── delivery_schedule.rs
│   ├── milestone_schedule.rs
│   ├── recurring_schedule.rs
│   └── schedule_revision.rs
│
├── allocations/
│   ├── mod.rs
│   ├── location_reference.rs
│   ├── branch_reference.rs
│   ├── salesperson_reference.rs
│   ├── project_reference.rs
│   └── allocation_validation.rs
│
└── conversion/
    ├── mod.rs
    ├── from_quotation.rs
    ├── from_offer.rs
    ├── from_basket.rs
    ├── from_agreement.rs
    └── from_external_order.rs
```

### 32\. Sales order lifecycle

Draft

Submitted

Under validation

Approved

Confirmed

Awaiting fulfilment

Partially fulfilled

Fulfilled

Closed

Additional controlled states include rejected, suspended, backordered, disputed and cancelled.

Order, fulfilment, invoicing and settlement states shall be maintained as distinct dimensions.

An order can be fulfilled but unpaid, partially invoiced but not fully fulfilled, or paid in advance without having generated recognised revenue.

### PART XVIII — COMMERCIAL COMMITMENTS

### 33\. Commitments directory

```text
src/commitments/
├── mod.rs
├── sales_commitment.rs
├── commitment_line.rs
├── quantity_commitment.rs
├── service_commitment.rs
├── delivery_commitment.rs
├── milestone_commitment.rs
├── conditional_commitment.rs
├── capacity_reference.rs
├── reservation_reference.rs
├── remaining_obligation.rs
├── commitment_amendment.rs
├── commitment_release.rs
└── reconciliation.rs
```

A commercial commitment represents an obligation to fulfil agreed commercial terms.

It does not independently establish a recognised financial liability, contract liability or receivable.

### PART XIX — AVAILABILITY AND RESERVATIONS

### 34\. Availability directory

```text
src/availability/
├── mod.rs
├── availability_request.rs
├── availability_result.rs
├── availability_snapshot.rs
├── inventory_reference.rs
├── service_capacity_reference.rs
├── production_capacity_reference.rs
├── reservation_request.rs
├── reservation_confirmation.rs
├── reservation_expiry.rs
├── reservation_release.rs
├── promised_delivery.rs
├── backorder_request.rs
├── substitution_request.rs
└── reconciliation.rs
```

Sales shall consume authoritative availability and reservation outcomes.

Inventory shall determine physical availability. Transport or another applicable operational domain shall determine service capacity.

A cached availability figure is not proof that a resource has been reserved.

### PART XX — SALES EXECUTION

### 35\. Execution directory

```text
src/execution/
├── mod.rs
├── sale_request.rs
├── sale_execution.rs
├── sale_confirmation.rs
├── immediate_sale.rs
├── credit_sale.rs
├── advance_sale.rs
├── instalment_sale.rs
├── deferred_sale.rs
├── pre_order.rs
├── backorder.rs
├── layaway.rs
├── made_to_order.rs
├── asset_sale.rs
├── direct_sale.rs
├── commercial_outcome.rs
└── reconciliation.rs
```

The simplified execution path shall support users who do not require quotations, formal orders or complex approvals.

All paths shall converge on shared business invariants and authoritative financial integration.

### PART XXI — RETAIL AND WHOLESALE

### 36\. Retail directory

```text
src/retail/
├── mod.rs
├── retail_sale.rs
├── counter_sale.rs
├── walk_in_customer.rs
├── basket_reference.rs
├── barcode_reference.rs
├── weighed_item.rs
├── variable_quantity_item.rs
├── mixed_basket.rs
├── suspended_sale.rs
├── resumed_sale.rs
├── price_override_reference.rs
├── receipt_request.rs
├── till_reference.rs
├── taking_reference.rs
├── settlement_reference.rs
└── reconciliation.rs
```

Existing POS device registration and taking records shall remain within their current authority.

Sales shall own the commercial meaning of the retail transaction.

### 37\. Wholesale directory

```text
src/wholesale/
├── mod.rs
├── wholesale_order.rs
├── bulk_quantity.rs
├── minimum_order_policy.rs
├── quantity_break_reference.rs
├── negotiated_terms.rs
├── distributor_order.rs
├── reseller_order.rs
├── recurring_order.rs
├── consolidated_order.rs
├── split_delivery.rs
└── reconciliation.rs
```

Wholesale purchasing requirements and quantity conditions shall be configurable rather than permanently hardcoded.

### PART XXII — SERVICES AND SUBSCRIPTIONS

### 38\. Services directory

```text
src/services/
├── mod.rs
├── service_sale.rs
├── service_order.rs
├── service_scope.rs
├── service_unit.rs
├── service_schedule.rs
├── appointment_reference.rs
├── service_capacity_reference.rs
├── time_based_service.rs
├── usage_based_service.rs
├── fixed_price_service.rs
├── milestone_service.rs
├── service_completion.rs
├── service_acceptance.rs
└── reconciliation.rs
```

Service sales shall support professional services, passenger journeys, freight, accommodation, equipment hire, maintenance and other applicable commercial services.

The actual service execution shall remain with the appropriate operational authority.

### 39\. Subscriptions directory

```text
src/subscriptions/
├── mod.rs
├── subscription_offer.rs
├── plan_reference.rs
├── commercial_acceptance.rs
├── subscription_creation_request.rs
├── subscription_reference.rs
├── upgrade_request.rs
├── downgrade_request.rs
├── renewal_opportunity.rs
├── cancellation_request.rs
├── commercial_retention_offer.rs
└── reconciliation.rs
```

Existing `invoicing/src/billing.rs` shall remain the commercial subscription billing authority.

Sales shall not maintain independent recurring invoice schedules, proration arithmetic or subscription balances.

### PART XXIII — PROJECT AND CONTRACT SALES

### 40\. Projects directory

```text
src/projects/
├── mod.rs
├── project_sale.rs
├── project_reference.rs
├── contract_reference.rs
├── scope_of_work.rs
├── deliverable.rs
├── milestone.rs
├── progress_reference.rs
├── variation_order.rs
├── retention_reference.rs
├── certification_reference.rs
├── milestone_acceptance.rs
├── billing_request.rs
└── closure.rs
```

This shall support construction contracts, engineering projects, long-term services, manufacturing contracts and other commercial arrangements fulfilled over time.

Accounting shall determine whether revenue is recognised at a point in time or over time.

Sales shall provide verified progress and contractual evidence.

### PART XXIV — CONSIGNMENT AND COMMISSION SALES

### 41\. Consignment directory

```text
src/consignment/
├── mod.rs
├── consignment_agreement_reference.rs
├── consignor_reference.rs
├── consignee_reference.rs
├── consigned_resource_reference.rs
├── consignment_sale.rs
├── sale_confirmation.rs
├── ownership_transfer_reference.rs
├── unsold_resource_reference.rs
├── return_reference.rs
├── settlement_reference.rs
└── reconciliation.rs
```

### 42\. Commissions directory

```text
src/commissions/
├── mod.rs
├── commission_agreement_reference.rs
├── agent_reference.rs
├── salesperson_reference.rs
├── commission_basis.rs
├── commission_eligibility.rs
├── qualifying_sale.rs
├── commission_calculation_request.rs
├── commission_result_reference.rs
├── reversal_reference.rs
└── reconciliation.rs
```

Payroll, Payables, Costing and Accounting shall determine the applicable financial consequences of commissions.

Sales shall provide the qualifying commercial facts.

### PART XXV — AUCTIONS AND MARKETPLACES

### 43\. Auctions directory

```text
src/auctions/
├── mod.rs
├── auction.rs
├── auction_lot.rs
├── auction_method.rs
├── participant_reference.rs
├── eligibility_reference.rs
├── reserve_price_reference.rs
├── bid.rs
├── bid_revision.rs
├── bid_validation.rs
├── bidding_window.rs
├── auction_closure.rs
├── winning_bid.rs
├── award_confirmation.rs
├── failed_auction.rs
└── order_conversion.rs
```

Auction mechanisms shall be configurable and subject to applicable commercial, legal and security requirements.

### 44\. Marketplace directory

```text
src/marketplace/
├── mod.rs
├── marketplace_reference.rs
├── seller_reference.rs
├── buyer_reference.rs
├── commercial_role.rs
├── marketplace_order.rs
├── seller_order_allocation.rs
├── multi_seller_order.rs
├── commission_reference.rs
├── fulfilment_allocation.rs
├── return_allocation.rs
├── dispute_reference.rs
├── settlement_reference.rs
└── reconciliation.rs
```

Marketplace transactions must preserve the independent financial and data ownership of every participating organisation.

Accounting shall determine principal-versus-agent treatment and gross-versus-net revenue presentation.

### PART XXVI — INTERNATIONAL SALES

### 45\. International directory

```text
src/international/
├── mod.rs
├── export_sale.rs
├── cross_border_customer.rs
├── jurisdiction_reference.rs
├── origin_reference.rs
├── destination_reference.rs
├── currency_reference.rs
├── exchange_rate_reference.rs
├── trade_terms_reference.rs
├── customs_reference.rs
├── export_licence_reference.rs
├── trade_restriction_reference.rs
├── origin_certificate_reference.rs
├── shipping_document_reference.rs
├── insurance_reference.rs
├── trade_finance_reference.rs
├── tax_result_reference.rs
└── compliance_evidence.rs
```

### 46\. Worldwide commercial support

| Requirement                    | Authoritative integration    |
| ------------------------------ | ---------------------------- |
| Multiple currencies            | Currency foundation          |
| Exchange rates                 | Market Data                  |
| International commercial terms | Contracts and Reference Data |
| Export classifications         | Classification               |
| Export duties and taxes        | Taxation                     |
| Trade restrictions             | Compliance                   |
| International logistics        | Transport                    |
| Trade finance                  | Finance                      |
| Cargo insurance                | Insurance                    |
| Foreign customer identity      | Identity                     |
| Financial recognition          | Accounting                   |

Sales must not assume that every country uses the same currency, taxation framework, address format, measurement system or commercial practices.

### PART XXVII — INTERCOMPANY AND NON-MONETARY SALES

### 47\. Intercompany directory

```text
src/intercompany/
├── mod.rs
├── intercompany_sale.rs
├── selling_entity_reference.rs
├── purchasing_entity_reference.rs
├── related_party_reference.rs
├── transfer_price_reference.rs
├── reciprocal_order_reference.rs
├── reciprocal_agreement_reference.rs
├── fulfilment_evidence.rs
├── reconciliation.rs
└── consolidation_reference.rs
```

Accounting shall remain responsible for consolidation, elimination entries and related-party financial reporting.

### 48\. Non-monetary directory

```text
src/non_monetary/
├── mod.rs
├── exchange_agreement.rs
├── barter_sale.rs
├── consideration_reference.rs
├── commodity_consideration.rs
├── service_consideration.rs
├── mixed_consideration.rs
├── valuation_reference.rs
├── fulfilment_evidence.rs
└── reconciliation.rs
```

Non-monetary transactions shall support applicable exchanges of goods, services and commodities.

Valuation and financial recognition shall remain with the appropriate authoritative components.

### PART XXVIII — FULFILMENT

### 49\. Fulfilment directory

```text
src/fulfilment/
├── mod.rs
├── fulfilment.rs
├── fulfilment_line.rs
├── fulfilment_schedule.rs
├── fulfilment_request.rs
├── reservation_reference.rs
├── picking_reference.rs
├── packing_reference.rs
├── dispatch_reference.rs
├── service_execution_reference.rs
├── production_reference.rs
├── partial_fulfilment.rs
├── outstanding_quantity.rs
├── split_fulfilment.rs
├── consolidated_fulfilment.rs
├── drop_shipment.rs
├── substitution.rs
├── backorder.rs
├── delay.rs
├── failed_fulfilment.rs
└── completion.rs
```

Inventory shall retain picking, packing, physical stock movement and warehouse operations.

Sales shall track whether the seller's commercial obligation has been fulfilled.

### 50\. Delivery directory

```text
src/delivery/
├── mod.rs
├── delivery_requirement.rs
├── delivery_schedule.rs
├── delivery_reference.rs
├── shipment_reference.rs
├── transport_reference.rs
├── customer_collection.rs
├── direct_delivery.rs
├── partial_delivery.rs
├── delivery_confirmation.rs
├── proof_of_delivery_reference.rs
├── delivery_exception.rs
└── reconciliation.rs
```

### 51\. Acceptance directory

```text
src/acceptance/
├── mod.rs
├── acceptance.rs
├── acceptance_line.rs
├── acceptance_criteria.rs
├── full_acceptance.rs
├── partial_acceptance.rs
├── conditional_acceptance.rs
├── rejection.rs
├── service_acceptance.rs
├── milestone_acceptance.rs
├── acceptance_evidence.rs
└── correction.rs
```

Dispatch, delivery, customer acceptance and financial recognition must remain distinguishable.

### PART XXIX — AMENDMENTS AND CANCELLATIONS

### 52\. Amendments directory

```text
src/amendments/
├── mod.rs
├── amendment_request.rs
├── amendment_reason.rs
├── quantity_change.rs
├── price_change.rs
├── delivery_change.rs
├── customer_change.rs
├── commercial_term_change.rs
├── change_order.rs
├── approval_invalidation.rs
├── reservation_adjustment_reference.rs
├── financial_adjustment_reference.rs
└── completion.rs
```

### 53\. Cancellations directory

```text
src/cancellations/
├── mod.rs
├── cancellation_request.rs
├── cancellation_reason.rs
├── cancellation_eligibility.rs
├── partial_cancellation.rs
├── customer_confirmation.rs
├── reservation_release_reference.rs
├── contractual_consequence.rs
├── refund_reference.rs
├── credit_note_reference.rs
└── completion.rs
```

Completed fulfilment and posted financial history shall never be silently erased when a sales order is amended or cancelled.

### PART XXX — RETURNS AND EXCHANGES

### 54\. Returns directory

```text
src/returns/
├── mod.rs
├── return_request.rs
├── return_line.rs
├── original_sale_reference.rs
├── return_reason.rs
├── return_policy.rs
├── return_eligibility.rs
├── return_authorisation.rs
├── return_quantity.rs
├── return_receipt_reference.rs
├── condition_evidence.rs
├── inventory_disposition_reference.rs
├── refund_request.rs
├── refund_reference.rs
├── credit_note_reference.rs
├── replacement_reference.rs
├── return_completion.rs
└── reconciliation.rs
```

### 55\. Exchanges directory

```text
src/exchanges/
├── mod.rs
├── exchange_request.rs
├── original_sale_reference.rs
├── return_reference.rs
├── replacement_order_reference.rs
├── price_difference_reference.rs
├── settlement_adjustment_reference.rs
├── approval_reference.rs
├── exchange_completion.rs
└── reconciliation.rs
```

An exchange shall preserve the relationship between the original sale, returned resources and replacement transaction.

It must not conceal financial adjustments by overwriting the original sale.

### PART XXXI — WARRANTIES AND AFTER-SALES

### 56\. Warranties directory

```text
src/warranties/
├── mod.rs
├── warranty_reference.rs
├── warranty_entitlement.rs
├── coverage_reference.rs
├── original_sale_reference.rs
├── serial_number_reference.rs
├── warranty_period.rs
├── claim_request.rs
├── claim_eligibility.rs
├── repair_reference.rs
├── replacement_reference.rs
├── refund_reference.rs
└── claim_resolution.rs
```

### 57\. After-sales directory

```text
src/after_sales/
├── mod.rs
├── service_request.rs
├── customer_feedback.rs
├── complaint_reference.rs
├── follow_up_reference.rs
├── satisfaction_record.rs
├── corrective_action_reference.rs
├── replacement_request.rs
├── renewal_opportunity.rs
└── closure.rs
```

Warranty provisions and related financial obligations shall remain with Accounting and Liabilities.

Actual repairs and service execution shall remain with their applicable operational domains.

### PART XXXII — DISPUTES AND LOYALTY

### 58\. Disputes directory

```text
src/disputes/
├── mod.rs
├── sales_dispute.rs
├── dispute_category.rs
├── disputed_order_line.rs
├── disputed_quantity.rs
├── disputed_amount_reference.rs
├── disputed_terms.rs
├── supporting_evidence.rs
├── customer_response.rs
├── escalation_reference.rs
├── resolution_agreement_reference.rs
├── financial_adjustment_reference.rs
└── closure.rs
```

### 59\. Loyalty directory

```text
src/loyalty/
├── mod.rs
├── programme_reference.rs
├── customer_membership_reference.rs
├── qualifying_sale.rs
├── earning_request.rs
├── earning_result_reference.rs
├── redemption_request.rs
├── redemption_result_reference.rs
├── reward_reference.rs
├── expiry_reference.rs
├── reversal_reference.rs
└── reconciliation.rs
```

Sales shall manage qualifying commercial events and redemption requests.

Any future authoritative loyalty programme engine must have one defined owner. Sales shall not maintain competing reward balances or independently calculate associated financial liabilities.

### PART XXXIII — COMMERCIAL TERMS

### 60\. Commercial terms directory

```text
src/commercial_terms/
├── mod.rs
├── terms.rs
├── terms_version.rs
├── pricing_terms.rs
├── quantity_terms.rs
├── discount_terms.rs
├── delivery_terms.rs
├── acceptance_terms.rs
├── settlement_terms.rs
├── credit_terms_reference.rs
├── warranty_terms.rs
├── return_terms.rs
├── currency_terms.rs
├── tax_terms_reference.rs
├── title_transfer_reference.rs
├── risk_transfer_reference.rs
├── termination_terms.rs
└── validation.rs
```

Commercial terms shall be versioned, historically reproducible and bound to the applicable customer acceptance.

### PART XXXIV — APPROVALS AND INTERNAL CONTROLS

### 61\. Approvals directory

```text
src/approvals/
├── mod.rs
├── approval_requirement.rs
├── approval_request.rs
├── approval_scope.rs
├── approval_reference.rs
├── approval_evidence.rs
├── quotation_approval.rs
├── price_override_approval.rs
├── order_approval.rs
├── credit_exception_reference.rs
├── commercial_exception_approval.rs
├── amendment_approval.rs
├── return_approval.rs
├── cancellation_approval.rs
└── invalidation.rs
```

### 62\. Controls directory

```text
src/controls/
├── mod.rs
├── control_policy.rs
├── control_result.rs
├── segregation_of_duties.rs
├── duplicate_order.rs
├── duplicate_sale.rs
├── customer_eligibility.rs
├── credit_control_reference.rs
├── price_integrity.rs
├── discount_integrity.rs
├── margin_policy_reference.rs
├── availability_control.rs
├── approval_integrity.rs
├── order_revision_control.rs
├── fulfilment_integrity.rs
├── return_quantity_control.rs
├── refund_reference_control.rs
├── related_party_check.rs
├── conflict_of_interest.rs
└── control_evidence.rs
```

### 63\. Control requirements

| Activity            | Required control                 |
| ------------------- | -------------------------------- |
| Prepare quotation   | Applicable pricing authority     |
| Override price      | Approved exception authority     |
| Confirm credit sale | Authoritative credit decision    |
| Confirm order       | Applicable commercial authority  |
| Reserve inventory   | Authoritative Inventory outcome  |
| Dispatch resources  | Verified fulfilment authority    |
| Recognise revenue   | Accounting authority             |
| Issue invoice       | Invoicing authority              |
| Execute settlement  | Applicable settlement authority  |
| Authorise return    | Applicable return policy         |
| Execute refund      | Independent settlement authority |

Individual users and small businesses shall be supported without imposing unnecessary enterprise staffing requirements.

Applicable legal and security requirements shall nevertheless remain enforceable.

### PART XXXV — LIFECYCLE AND EVIDENCE

### 64\. Lifecycle directory

```text
src/lifecycle/
├── mod.rs
├── sales_case.rs
├── commercial_state.rs
├── fulfilment_state.rs
├── invoicing_state_reference.rs
├── settlement_state_reference.rs
├── recognition_state_reference.rs
├── transition.rs
├── transition_guard.rs
├── transition_evidence.rs
├── suspension.rs
├── resumption.rs
├── completion.rs
├── closure.rs
└── reconciliation.rs
```

### 65\. Evidence directory

```text
src/evidence/
├── mod.rs
├── evidence_reference.rs
├── customer_evidence.rs
├── enquiry_evidence.rs
├── quotation_evidence.rs
├── price_evidence.rs
├── offer_acceptance_evidence.rs
├── agreement_evidence.rs
├── order_evidence.rs
├── approval_evidence.rs
├── reservation_evidence.rs
├── fulfilment_evidence.rs
├── delivery_evidence.rs
├── acceptance_evidence.rs
├── invoice_reference.rs
├── settlement_reference.rs
├── recognition_reference.rs
├── return_evidence.rs
├── chronology.rs
└── verification.rs
```

Every material commercial decision shall be traceable to its original inputs, authority, revision and applicable policy.

Sales evidence shall not become a second financial ledger.

### PART XXXVI — INTEGRATION CONTRACTS

### 66\. Integration directory

```text
src/integration/
├── mod.rs
├── contracts.rs
├── authority_reference.rs
├── operation_context.rs
│
├── catalogue/
│   ├── mod.rs
│   ├── offering_reference.rs
│   ├── price_request.rs
│   └── offering_snapshot.rs
│
├── inventory/
│   ├── mod.rs
│   ├── availability_request.rs
│   ├── reservation_request.rs
│   ├── fulfilment_request.rs
│   ├── movement_reference.rs
│   └── return_reference.rs
│
├── invoicing/
│   ├── mod.rs
│   ├── customer_reference.rs
│   ├── discount_request.rs
│   ├── discount_result.rs
│   ├── invoice_request.rs
│   ├── invoice_reference.rs
│   ├── credit_note_reference.rs
│   └── subscription_reference.rs
│
├── receivables/
│   ├── mod.rs
│   ├── credit_request.rs
│   ├── credit_decision.rs
│   ├── debtor_reference.rs
│   └── obligation_reference.rs
│
├── accounting/
│   ├── mod.rs
│   ├── sale_fact.rs
│   ├── fulfilment_fact.rs
│   ├── acceptance_fact.rs
│   ├── contract_fact.rs
│   ├── return_fact.rs
│   └── recognition_outcome.rs
│
├── payments/
│   ├── mod.rs
│   ├── till_reference.rs
│   ├── taking_reference.rs
│   ├── settlement_request.rs
│   ├── settlement_reference.rs
│   └── refund_reference.rs
│
├── taxation/
│   ├── mod.rs
│   ├── tax_context.rs
│   └── tax_result_reference.rs
│
├── costing/
│   ├── mod.rs
│   ├── cost_request.rs
│   ├── cost_reference.rs
│   └── margin_reference.rs
│
├── transport/
│   ├── mod.rs
│   ├── capacity_reference.rs
│   ├── delivery_request.rs
│   └── delivery_confirmation.rs
│
├── assets/
│   ├── mod.rs
│   ├── disposal_fact.rs
│   └── disposal_reference.rs
│
├── workflow/
│   ├── mod.rs
│   ├── approval_request.rs
│   └── approval_outcome.rs
│
└── platform/
    ├── mod.rs
    ├── identity_reference.rs
    ├── security_evidence.rs
    ├── document_reference.rs
    ├── capability_reference.rs
    ├── event_contract.rs
    ├── notification_contract.rs
    └── reference_data_snapshot.rs
```

These modules shall contain Sales-owned contracts and references only.

Application orchestration shall connect the authoritative implementations without introducing prohibited domain-to-domain dependencies.

### 67\. End-to-end transaction processing

Consider a retailer selling ten items for $20 each. The authoritative inventory cost is $12 per item. Assume an immediate cash sale, no tax and that the applicable revenue-recognition criteria are satisfied.

Commercial sale

### $200

Sales confirms the commercial transaction.

Inventory fulfilment

### 10 units

Inventory confirms the physical stock movement.

Cost determination

### $120

Costing provides authoritative cost evidence.

Settlement confirmation

### $200

Applicable settlement authority confirms the cash receipt.

Financial recognition

### $200 revenue

Accounting determines the appropriate financial treatment.

Authoritative posting

### $80 gross profit

Ledger Core records the approved financial entries; reporting derives the resulting profit.

Illustrative accounting entries:

| Account            | Debit | Credit |
| ------------------ | ----- | ------ |
| Cash               | $200  |        |
| Sales revenue      |       | $200   |
| Cost of goods sold | $120  |        |
| Inventory          |       | $120   |
| Total              | $320  | $320   |

Sales shall not contain these journal templates as an independent posting engine.

Accounting determines the applicable entries. Ledger Core performs authoritative posting.

### Illustrative commercial performance

Revenue: $200

$120

$80

Cost of goods sold

Gross profit

Gross margin

### 40%

Gross profit

### $80

### PART XXXVII — CONTINUOUS FINANCIAL VISIBILITY

### 68\. Immediate financial processing

When an authorised sales event creates a financial recognition requirement, the application shall immediately submit the applicable facts to Accounting.

Users shall not have to wait for monthly or annual closing before viewing recognised sales, revenue, inventory costs or other financial consequences.

| Information            | Authoritative source              |
| ---------------------- | --------------------------------- |
| Sales opportunities    | Sales                             |
| Quotations             | Sales                             |
| Confirmed orders       | Sales                             |
| Outstanding fulfilment | Sales                             |
| Available stock        | Inventory                         |
| Recognised revenue     | Accounting                        |
| Issued invoices        | Invoicing                         |
| Customer balances      | Receivables                       |
| Confirmed settlements  | Settlement authority              |
| Cost of goods sold     | Accounting and Costing            |
| Gross profit           | Authoritative financial reporting |
| Posted entries         | Ledger Core                       |

The application shall distinguish commercial confirmation from successful financial posting.

### 69\. Financial recognition boundaries

| Commercial event  | Financial implication                               |
| ----------------- | --------------------------------------------------- |
| Customer enquiry  | Normally none                                       |
| Quotation issued  | Normally none                                       |
| Offer accepted    | Commercial commitment; recognition depends on facts |
| Order confirmed   | Not automatically revenue                           |
| Advance received  | Applicable asset and contract-liability treatment   |
| Goods delivered   | Recognition assessment                              |
| Service performed | Recognition assessment                              |
| Invoice issued    | Applicable billing and financial treatment          |
| Customer pays     | Settlement treatment                                |
| Return accepted   | Applicable financial adjustment                     |
| Warranty claim    | Applicable obligation assessment                    |

The applicable accounting framework shall determine actual financial recognition.

### PART XXXVIII — RECONCILIATION

### 70\. Reconciliation directory

```text
src/reconciliation/
├── mod.rs
├── reconciliation_case.rs
├── reconciliation_request.rs
├── quotation_to_order.rs
├── order_to_reservation.rs
├── order_to_fulfilment.rs
├── fulfilment_to_delivery.rs
├── delivery_to_acceptance.rs
├── fulfilment_to_invoice.rs
├── invoice_to_receivable.rs
├── sale_to_settlement.rs
├── sale_to_recognition.rs
├── return_to_inventory.rs
├── return_to_adjustment.rs
├── commission_reconciliation.rs
├── discrepancy.rs
├── remediation_request.rs
└── reconciliation_result.rs
```

Reconciliation must detect genuine discrepancies.

It shall never report zero discrepancies merely because an integration is unavailable or no comparison has been performed.

### PART XXXIX — PERSISTENCE AND QUERIES

### 71\. Persistence directory

```text
src/persistence/
├── mod.rs
├── contracts.rs
├── customer_relationship_repository.rs
├── enquiry_repository.rs
├── opportunity_repository.rs
├── quotation_repository.rs
├── offer_repository.rs
├── basket_repository.rs
├── agreement_repository.rs
├── order_repository.rs
├── fulfilment_repository.rs
├── acceptance_repository.rs
├── return_repository.rs
├── dispute_repository.rs
├── evidence_repository.rs
├── operation_repository.rs
└── transaction_contract.rs
```

The existing database adapters shall implement durable persistence and transactional guarantees.

Sales shall not establish separate SQLite or PostgreSQL engines.

### 72\. Queries directory

```text
src/queries/
├── mod.rs
├── query_context.rs
├── filters.rs
├── pagination.rs
├── sorting.rs
├── historical_query.rs
├── customer_query.rs
├── opportunity_query.rs
├── quotation_query.rs
├── order_query.rs
├── fulfilment_query.rs
├── return_query.rs
├── dispute_query.rs
└── evidence_query.rs
```

Retrieval shall support stable pagination, historical snapshots and verified Book isolation.

A fixed result limit must not silently truncate authoritative calculations.

### 73\. Projections directory

```text
src/projections/
├── mod.rs
├── sales_summary.rs
├── opportunity_pipeline.rs
├── quotation_register.rs
├── order_register.rs
├── outstanding_orders.rs
├── outstanding_fulfilment.rs
├── channel_performance_view.rs
├── product_sales_view.rs
├── customer_sales_view.rs
├── salesperson_performance_view.rs
├── returns_view.rs
├── commercial_commitment_view.rs
├── financial_reference_view.rs
└── projection_reconciliation.rs
```

Projections shall be reconstructable operational views, not competing authoritative financial balances.

### PART XL — SALES EVENTS

### 74\. Events directory

```text
src/events/
├── mod.rs
├── event_contract.rs
├── enquiry_created.rs
├── opportunity_created.rs
├── quotation_issued.rs
├── quotation_accepted.rs
├── quotation_expired.rs
├── offer_accepted.rs
├── basket_converted.rs
├── agreement_established.rs
├── order_created.rs
├── order_confirmed.rs
├── order_amended.rs
├── order_cancelled.rs
├── reservation_confirmed.rs
├── fulfilment_recorded.rs
├── delivery_confirmed.rs
├── acceptance_recorded.rs
├── invoice_requested.rs
├── recognition_requested.rs
├── return_requested.rs
├── return_authorised.rs
├── exchange_completed.rs
├── dispute_opened.rs
└── sales_case_closed.rs
```

Events shall identify their originating operation, Book scope, aggregate revision, schema version and evidence references.

Event delivery may occur more than once. Business effects must remain idempotent.

The existing Events platform shall retain transport, subscription and delivery infrastructure.

### PART XLI — OFFLINE-FIRST SALES

### 75\. Offline directory

```text
src/offline/
├── mod.rs
├── offline_profile.rs
├── offline_capabilities.rs
├── local_customer_reference.rs
├── local_offering_snapshot.rs
├── local_price_snapshot.rs
├── local_basket.rs
├── local_quotation.rs
├── local_order.rs
├── local_sale.rs
├── local_return_request.rs
├── authority_snapshot.rs
├── stock_allocation_reference.rs
├── credit_allocation_reference.rs
├── deferred_confirmation.rs
├── deferred_submission.rs
├── freshness_requirements.rs
└── reconnect_reconciliation.rs
```

### 76\. Offline operation matrix

| Operation                              | Offline behaviour                                                |
| -------------------------------------- | ---------------------------------------------------------------- |
| Browse cached offerings                | Supported with freshness information                             |
| Create basket                          | Supported                                                        |
| Prepare quotation                      | Supported with valid pricing evidence                            |
| Record customer enquiry                | Supported                                                        |
| Draft order                            | Supported                                                        |
| Complete local authoritative sale      | Supported under applicable authority                             |
| Sell shared enterprise inventory       | Requires authoritative reservation or preallocated stock         |
| Approve credit sale                    | Requires valid credit authority                                  |
| Issue invoice                          | Through available authoritative Invoicing implementation         |
| Record cash receipt evidence           | Supported under applicable authority                             |
| Confirm external electronic settlement | Requires authoritative confirmation                              |
| Process return                         | Subject to applicable evidence and authority                     |
| Post financial entries                 | Through available authoritative local or remote financial engine |
| Synchronise records                    | When authorised connectivity becomes available                   |

An offline sole trader operating an authoritative local Book shall be able to continue selling without internet connectivity.

A disconnected enterprise terminal must not promise inventory or credit beyond its verified authority.

### PART XLII — SYNCHRONISATION AND FEDERATION

### 77\. Synchronisation directory

```text
src/synchronisation/
├── mod.rs
├── operation_manifest.rs
├── revision_reference.rs
├── pending_operations.rs
├── dependency_order.rs
├── duplicate_detection.rs
├── conflict_classification.rs
├── conflict_resolution.rs
├── authority_revalidation.rs
├── acknowledgement.rs
├── reconciliation.rs
└── federation/
    ├── mod.rs
    ├── peer_reference.rs
    ├── quotation_exchange.rs
    ├── order_exchange.rs
    ├── acknowledgement_exchange.rs
    ├── fulfilment_exchange.rs
    ├── invoice_reference_exchange.rs
    └── evidence_verification.rs
```

### 78\. Federated Sales and Procurement

### Buyer

Procurement

Requirements, supplier orders and purchasing commitments

### Seller

Sales

Commercial offers, customer orders and fulfilment

### Authorised commercial exchange

Quotations · Purchase orders · Sales confirmations · Delivery evidence · Invoice references

Buyer's independent financial Book

Seller's independent financial Book

Where both participants use Vimbai, their respective commercial records may be exchanged through authorised federation.

Neither organisation shall gain automatic access to the other's financial records, customer lists, supplier prices or internal operations.

### PART XLIII — CONCURRENCY

### 79\. Concurrency directory

```text
src/concurrency/
├── mod.rs
├── aggregate_revision.rs
├── optimistic_concurrency.rs
├── idempotency_contract.rs
├── concurrent_basket.rs
├── concurrent_order.rs
├── concurrent_amendment.rs
├── reservation_coordination.rs
├── concurrent_fulfilment.rs
├── concurrent_return.rs
├── promotion_redemption_coordination.rs
├── duplicate_operation.rs
├── conflict_detection.rs
└── reconciliation.rs
```

### 80\. Critical concurrency guarantees

| Scenario                                     | Required behaviour                              |
| -------------------------------------------- | ----------------------------------------------- |
| Two customers purchase the final stock item  | Inventory authorises only permitted allocations |
| Same checkout submitted twice                | One commercial effect                           |
| Two users amend the same order               | Revision conflict detected                      |
| Two channels submit the same external order  | Duplicate prevented                             |
| Multiple users redeem a limited promotion    | Authoritative redemption constraints preserved  |
| Return races with fulfilment                 | Consistent business outcome                     |
| Cancellation races with dispatch             | Explicit reconciliation                         |
| Concurrent credit sales                      | Authoritative credit limits preserved           |
| Two return requests target the same quantity | Duplicate return allocation prevented           |
| Posting acknowledgement is lost              | Existing outcome recovered without reposting    |

Sales shall define these business invariants. Existing persistence and runtime authorities shall provide the required concurrency mechanisms.

### PART XLIV — RESILIENCE AND RECOVERY

### 81\. Resilience directory

```text
src/resilience/
├── mod.rs
├── failure_classification.rs
├── dependency_failure.rs
├── interrupted_checkout.rs
├── interrupted_order.rs
├── interrupted_reservation.rs
├── interrupted_fulfilment.rs
├── interrupted_invoicing.rs
├── interrupted_recognition.rs
├── interrupted_return.rs
├── indeterminate_outcome.rs
├── degraded_operation.rs
├── retry_contract.rs
├── compensation_request.rs
└── failure_isolation.rs
```

### 82\. Recovery directory

```text
src/recovery/
├── mod.rs
├── recovery_plan.rs
├── operation_recovery.rs
├── pending_order_recovery.rs
├── reservation_recovery.rs
├── fulfilment_recovery.rs
├── invoice_outcome_recovery.rs
├── settlement_outcome_recovery.rs
├── recognition_outcome_recovery.rs
├── return_recovery.rs
├── projection_reconstruction.rs
├── evidence_reconstruction.rs
└── verification.rs
```

### 83\. Failure handling

| Failure                               | Required response                          |
| ------------------------------------- | ------------------------------------------ |
| Power loss during checkout            | Recover durable transaction state          |
| Network loss after order confirmation | Resolve authoritative order outcome        |
| Inventory unavailable                 | Do not invent stock availability           |
| Invoicing unavailable                 | Preserve pending billing request           |
| Accounting unavailable                | Preserve pending recognition requirement   |
| Settlement outcome unknown            | Resolve before repeating settlement        |
| Duplicate event                       | Prevent duplicate business effects         |
| Invalid external order                | Reject or quarantine                       |
| Storage exhausted                     | Stop unsafe writes                         |
| One organisation fails                | Isolate affected organisation              |
| Projection corruption                 | Reconstruct from authoritative evidence    |
| Return processing interrupted         | Resume or reconcile the existing operation |

For cross-authority operations, application orchestration shall use durable operation records, verified outcomes and applicable compensation mechanisms.

It must not claim that independent distributed operations are globally atomic unless the actual implementation provides that guarantee.

### PART XLV — SECURITY AND PRIVACY

### 84\. Security directory

```text
src/security/
├── mod.rs
├── threat_model.rs
├── operation_authority.rs
├── scope_validation.rs
├── customer_identity_evidence.rs
├── price_override_evidence.rs
├── approval_evidence.rs
├── order_integrity.rs
├── fulfilment_integrity.rs
├── document_integrity.rs
├── return_integrity.rs
├── refund_reference_integrity.rs
├── replay_protection.rs
├── fraud_indicator_reference.rs
├── security_decision_reference.rs
└── verification.rs
```

### 85\. Privacy directory

```text
src/privacy/
├── mod.rs
├── data_classification.rs
├── customer_privacy.rs
├── commercial_confidentiality.rs
├── pricing_confidentiality.rs
├── channel_visibility.rs
├── organisation_isolation.rs
├── consent_reference.rs
├── disclosure_policy_reference.rs
├── retention_reference.rs
├── sovereignty_constraints.rs
└── diagnostics_redaction.rs
```

### 86\. Threat model

| Threat                       | Required protection                      |
| ---------------------------- | ---------------------------------------- |
| Unauthorised discount        | Verified pricing authority               |
| Fraudulent price override    | Revision-bound approval                  |
| Duplicate checkout           | Idempotency                              |
| Fictitious sale              | Verified operational evidence            |
| False delivery               | Authoritative fulfilment confirmation    |
| Duplicate refund             | Original-sale and settlement references  |
| Return without entitlement   | Return eligibility validation            |
| Credit limit bypass          | Authoritative Receivables decision       |
| Forged customer acceptance   | Verified evidence                        |
| Manipulated quotation        | Version and integrity verification       |
| Unauthorised employee access | Existing access-control enforcement      |
| Cross-Book leakage           | Scope isolation                          |
| Offline replay               | Operation identity and replay protection |
| Customer data exposure       | Data minimisation and confidentiality    |
| Malicious external document  | Secure document handling                 |

Sales shall consume authoritative security decisions rather than implement another zero-trust engine.

### PART XLVI — INTEROPERABILITY

### 87\. Interoperability directory

```text
src/interoperability/
├── mod.rs
├── import_contract.rs
├── export_contract.rs
├── external_identifier.rs
├── external_order_reference.rs
├── schema_mapping.rs
├── mapping_evidence.rs
├── compatibility.rs
├── electronic_commerce/
│   ├── mod.rs
│   ├── quotation_contract.rs
│   ├── order_contract.rs
│   ├── order_response_contract.rs
│   ├── dispatch_advice_contract.rs
│   └── return_contract.rs
├── standards/
│   ├── mod.rs
│   ├── ubl_reference.rs
│   ├── peppol_reference.rs
│   ├── edifact_reference.rs
│   ├── cxml_reference.rs
│   └── gs1_reference.rs
└── legacy/
    ├── mod.rs
    ├── spreadsheet_mapping.rs
    ├── paper_document_reference.rs
    └── external_system_mapping.rs
```

### 88\. Candidate international standards

| Standard   | Potential application                           |
| ---------- | ----------------------------------------------- |
| UBL        | Electronic commercial documents                 |
| Peppol     | Applicable order and business document exchange |
| UN/EDIFACT | Electronic data interchange                     |
| cXML       | Commercial ordering integrations                |
| GS1        | Product and logistics identification            |
| ISO 4217   | Currency identification                         |
| ISO 3166   | Country identification                          |
| ISO 8601   | Temporal representation                         |
| UCUM       | Applicable measurement units                    |
| UNSPSC     | Product and service classification              |

Supported editions, profiles, licensing and conformance requirements must be verified before implementation.

### PART XLVII — MIGRATION

### 89\. Migration directory

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── legacy_customer_reference.rs
├── legacy_quotation_reference.rs
├── legacy_order_reference.rs
├── legacy_sale_reference.rs
├── legacy_return_reference.rs
├── historical_price_reference.rs
├── historical_agreement_reference.rs
├── spreadsheet_import_contract.rs
├── paper_import_contract.rs
├── duplicate_detection.rs
├── identifier_mapping.rs
├── outstanding_order_reference.rs
├── historical_preservation.rs
├── validation.rs
└── reconciliation.rs
```

Vimbai shall support migration from handwritten sales books, receipts, spreadsheets, existing accounting systems, retail platforms and enterprise resource planning systems.

Multimodal and OCR infrastructure shall capture and extract information. Sales shall validate the commercial facts.

Imported historical sales must not automatically recreate financial entries that already exist.

### PART XLVIII — DIAGNOSTICS AND PERFORMANCE

### 90\. Diagnostics directory

```text
src/diagnostics/
├── mod.rs
├── sales_health.rs
├── operation_trace.rs
├── quotation_trace.rs
├── order_trace.rs
├── reservation_trace.rs
├── fulfilment_trace.rs
├── invoicing_trace.rs
├── recognition_trace.rs
├── return_trace.rs
├── reconciliation_trace.rs
├── dependency_health.rs
├── error_codes.rs
├── metrics_contract.rs
└── redaction.rs
```

### 91\. Performance directory

```text
src/performance/
├── mod.rs
├── batch_processing.rs
├── streaming_queries.rs
├── incremental_projections.rs
├── bounded_processing.rs
├── large_basket_processing.rs
├── large_order_processing.rs
├── customer_search_contract.rs
├── catalogue_lookup_contract.rs
├── cache_contract.rs
├── resource_budget.rs
└── performance_profile.rs
```

### 92\. Scalability requirements

| Dimension            | Requirement                                   |
| -------------------- | --------------------------------------------- |
| Customers            | No arbitrary permanent business-count ceiling |
| Products             | Scalable catalogue references                 |
| Sales orders         | Persistent, paginated retrieval               |
| Order lines          | Resource-aware processing                     |
| Sales channels       | Extensible channel bindings                   |
| Organisations        | Independent scope isolation                   |
| Branches             | Extensible organisational references          |
| Concurrent users     | Verified isolation and conflict handling      |
| Historical sales     | Scalable indexing                             |
| Low-powered devices  | Selective loading                             |
| Limited connectivity | Incremental, resumable exchange               |
| Large deployments    | Partitioning through existing infrastructure  |
| Resource consumption | Configurable and enforceable budgets          |

No arbitrary business capacity ceiling shall be hardcoded. Security and resource limits must nevertheless remain enforceable.

### PART XLIX — SALES PERFORMANCE

### 93\. Commercial performance measures

Sales shall provide authoritative operational inputs for reporting and analytics.

| Measure                       | Purpose                            |
| ----------------------------- | ---------------------------------- |
| Order count                   | Commercial activity                |
| Confirmed order value         | Commercial commitments             |
| Average order value           | Transaction characteristics        |
| Quotation conversion rate     | Commercial effectiveness           |
| Sales opportunity conversion  | Opportunity performance            |
| Order fulfilment rate         | Delivery effectiveness             |
| Return rate                   | Commercial quality                 |
| Repeat customer rate          | Customer retention                 |
| Sales cycle duration          | Commercial efficiency              |
| Channel performance           | Distribution effectiveness         |
| Salesperson performance       | Individual commercial contribution |
| Outstanding order value       | Unfulfilled commercial obligations |
| Revenue                       | Authoritative Accounting result    |
| Gross profit                  | Authoritative financial result     |
| Customer outstanding balances | Receivables result                 |

Confirmed order value, invoiced value, cash collected and recognised revenue must never be treated as interchangeable.

### PART L — USER EXPERIENCE

### 94\. Enterprise Sales workspace

### Sales

Illustrative commercial workspace

Recognised revenue

### $24,850

Accounting result

Open orders

### 126

Sales records

Pending quotations

### 38

Awaiting fulfilment

### 17

### Recognised revenue trend

New sale

Record a commercial transaction

Customers

Commercial relationships

Quotations

Offers and customer acceptance

Orders

Confirmed commercial obligations

Fulfilment

Delivery and service completion

Returns

Returns, exchanges and claims

Performance

Commercial and financial results

Hypothetical interface and data, not an existing implemented screen.

### 95\. Simplified Sales workspace

### My sales

 Offline

Today's recorded sales

### $87.50

12 completed local sales

New sale

Products

Sales history

Returns

### Recent sales

Vegetables

$12.50

Maize

$25.00

Fruit

$8.00

Illustrative offline sole-trader experience.

The Flutter application shall own presentation.

The Sales crate shall expose verified business commands, queries and outcomes without implementing screens or platform-specific UI code.

### PART LI — PUBLIC RUST CONTRACTS

### 96\. Proposed `lib.rs`

```rust
#![forbid(unsafe_code)]

//! Universal commercial sales domain.
//!
//! Owns customer commercial relationships,
//! enquiries, quotations, accepted offers,
//! sales orders, commercial commitments,
//! fulfilment obligations and returns.
//!
//! Financial recognition, invoicing,
//! receivables, inventory movements and
//! posting remain with their authoritative
//! components.

pub mod foundation;
pub mod context;
pub mod policies;
pub mod customers;
pub mod enquiries;
pub mod opportunities;
pub mod quotations;
pub mod offers;
pub mod baskets;
pub mod agreements;
pub mod orders;
pub mod commitments;
pub mod execution;
pub mod fulfilment;
pub mod acceptance;
pub mod returns;
pub mod integration;
pub mod queries;
pub mod verification;

mod persistence;
mod concurrency;
mod recovery;
```

Only genuine consumer-facing contracts shall be exposed publicly.

### 97\. Command contract

```rust
pub trait SalesCommandHandler {
    fn execute(
        &self,
        context: &SalesContext,
        command: SalesCommand,
    ) -> Result<SalesOutcome, SalesError>;
}
```

### 98\. Repository contract

```rust
pub trait SalesOrderRepository {
    fn load(
        &self,
        scope: &BookScope,
        id: &SalesOrderId,
    ) -> Result<Option<SalesOrder>, SalesError>;

    fn save(
        &self,
        scope: &BookScope,
        order: &SalesOrder,
        expected_revision: Revision,
    ) -> Result<Revision, SalesError>;
}
```

The actual persistence implementation must preserve aggregate updates, operation identity and required durable integration evidence within the applicable transaction boundary.

### 99\. Commercial recognition evidence

```rust
pub struct SalesRecognitionFact {
    pub operation_id: OperationId,
    pub sales_order_id: SalesOrderId,
    pub customer_reference: CustomerReference,
    pub commercial_amount: Money,
    pub currency_reference: CurrencyReference,
    pub effective_date: BusinessDate,
    pub fulfilment_reference: Option<FulfilmentReference>,
    pub acceptance_reference: Option<AcceptanceReference>,
    pub agreement_reference: Option<AgreementReference>,
    pub evidence_references: Vec<EvidenceReference>,
}
```

This contract communicates commercial facts. It does not instruct Accounting to recognise a predetermined amount of revenue.

### 100\. Proposed Cargo manifest

Following the inspected Invoicing package convention:

```toml
[package]
name = "vimbai_service_sales"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true

description = "Universal commercial sales domain"

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

These interfaces and dependencies are proposed and have not been compiled. Their final forms must be reconciled with actual workspace contracts.

### PART LII — CONFIGURATION AND SCHEMAS

### 101\. Configuration directory

```text
configuration/
├── README.md
├── profiles/
│   ├── personal.json
│   ├── household.json
│   ├── community.json
│   ├── sole-trader.json
│   └── company.json
├── policies/
│   ├── sales-methods.json
│   ├── approval-requirements.json
│   ├── pricing-requirements.json
│   ├── credit-requirements.json
│   ├── fulfilment-requirements.json
│   ├── return-requirements.json
│   └── exception-categories.json
├── channels/
│   └── channel-capabilities.json
├── lifecycle/
│   └── transition-policy.json
└── reference-data/
    └── required-datasets.json
```

### 102\. Schemas directory

```text
schemas/
├── README.md
├── customers/
│   └── relationship.schema.json
├── enquiries/
│   └── enquiry.schema.json
├── opportunities/
│   └── opportunity.schema.json
├── quotations/
│   ├── quotation.schema.json
│   └── quotation-line.schema.json
├── offers/
│   └── offer.schema.json
├── baskets/
│   └── basket.schema.json
├── agreements/
│   └── agreement.schema.json
├── orders/
│   ├── sales-order.schema.json
│   ├── order-line.schema.json
│   └── order-revision.schema.json
├── fulfilment/
│   └── fulfilment.schema.json
├── acceptance/
│   └── acceptance.schema.json
├── returns/
│   └── return.schema.json
└── evidence/
    └── sales-evidence.schema.json
```

Public API contracts shall reconcile with Vimbai's existing canonical `contracts/` infrastructure.

These local schemas shall not become a competing independently maintained public API specification.

### PART LIII — TESTING AND VERIFICATION

### 103\. Verification directory

```text
src/verification/
├── mod.rs
├── invariant_checks.rs
├── lifecycle_verification.rs
├── quotation_verification.rs
├── price_verification.rs
├── approval_verification.rs
├── order_verification.rs
├── reservation_verification.rs
├── fulfilment_verification.rs
├── return_verification.rs
├── reconciliation_verification.rs
├── evidence_verification.rs
└── conformance_report.rs
```

### 104\. Comprehensive test structure

```text
tests/
├── unit/
│   ├── customers.rs
│   ├── enquiries.rs
│   ├── quotations.rs
│   ├── offers.rs
│   ├── baskets.rs
│   ├── orders.rs
│   ├── fulfilment.rs
│   └── returns.rs
├── integration/
│   ├── catalogue_contract.rs
│   ├── inventory_contract.rs
│   ├── invoicing_contract.rs
│   ├── receivables_contract.rs
│   ├── accounting_contract.rs
│   ├── settlement_contract.rs
│   ├── taxation_contract.rs
│   └── costing_contract.rs
├── end_to_end/
│   ├── personal_sale.rs
│   ├── retail_sale.rs
│   ├── wholesale_sale.rs
│   ├── credit_sale.rs
│   ├── service_sale.rs
│   ├── subscription_sale.rs
│   ├── project_sale.rs
│   ├── international_sale.rs
│   └── return_and_exchange.rs
├── concurrency/
│   ├── concurrent_checkout.rs
│   ├── concurrent_orders.rs
│   ├── concurrent_reservations.rs
│   ├── concurrent_amendments.rs
│   └── concurrent_returns.rs
├── security/
│   ├── cross_book_access.rs
│   ├── forged_approval.rs
│   ├── price_manipulation.rs
│   ├── duplicate_refund.rs
│   └── unauthorised_order.rs
├── offline/
│   ├── local_sale.rs
│   ├── deferred_confirmation.rs
│   ├── stale_price_snapshot.rs
│   ├── offline_stock_allocation.rs
│   └── reconnect_reconciliation.rs
├── resilience/
│   ├── interrupted_checkout.rs
│   ├── interrupted_fulfilment.rs
│   ├── lost_acknowledgement.rs
│   └── recovery.rs
├── property/
│   ├── quantity_invariants.rs
│   ├── lifecycle_invariants.rs
│   ├── return_invariants.rs
│   └── idempotency_invariants.rs
└── regression/
    ├── no_duplicate_sale.rs
    ├── no_duplicate_posting.rs
    ├── no_duplicate_invoice.rs
    ├── no_duplicate_return.rs
    ├── no_unauthorised_discount.rs
    └── no_cross_book_leakage.rs
```

Tests requiring direct participation of multiple authoritative domains shall reside in the appropriate application or independent integration-test infrastructure where necessary to preserve dependency boundaries.

### 105\. Mandatory conformance scenarios

| Scenario                            | Expected result                            |
| ----------------------------------- | ------------------------------------------ |
| Duplicate checkout                  | One commercial effect                      |
| Invalid customer identity           | Applicable operation rejected              |
| Expired quotation                   | Revalidation required                      |
| Accepted price subsequently changes | Original accepted terms preserved          |
| Unauthorised price override         | Rejected                                   |
| Insufficient stock                  | Backorder or rejection according to policy |
| Concurrent purchase of last item    | No unauthorised overselling                |
| Credit limit exceeded               | Authoritative exception or rejection       |
| Partial delivery                    | Outstanding obligations preserved          |
| Invoice issued before fulfilment    | Separate billing and recognition states    |
| Advance settlement                  | No premature revenue recognition           |
| Duplicate fulfilment event          | No duplicate financial effect              |
| Return exceeds sold quantity        | Rejected                                   |
| Duplicate refund request            | Existing outcome recovered                 |
| Cancellation after partial delivery | Completed fulfilment preserved             |
| Accounting unavailable              | Recognition remains pending                |
| Lost financial acknowledgement      | Authoritative outcome resolved             |
| Offline stock authority exhausted   | Unsafe confirmation prevented              |
| Cross-Book access attempted         | Denied                                     |
| Device loses power                  | Durable state recovered                    |
| Commercial policy changes           | Historical versions preserved              |
| New Book type introduced            | Existing engine remains reusable           |
| New currency introduced             | Shared currency infrastructure reused      |
| Financial period remains open       | Current recognised results remain visible  |

### PART LIV — BENCHMARKING

### 106\. Benchmark directory

```text
benches/
├── basket_creation.rs
├── basket_update.rs
├── quotation_creation.rs
├── customer_lookup.rs
├── order_creation.rs
├── large_order_processing.rs
├── concurrent_checkout.rs
├── partial_fulfilment.rs
├── return_processing.rs
├── historical_queries.rs
├── projection_reconstruction.rs
└── constrained_device.rs
```

Benchmarks shall measure throughput, latency, memory consumption, storage growth, concurrency, network consumption and recovery performance.

No unmeasured production throughput or hardware support guarantee shall be claimed.

### PART LV — DOCUMENTATION ARCHITECTURE

### 107\. Documentation directory

```text
docs/
├── README.md
├── architecture/
│   ├── overview.md
│   ├── domain_boundaries.md
│   ├── authority_model.md
│   ├── dependency_model.md
│   └── lifecycle.md
├── commercial/
│   ├── customers.md
│   ├── enquiries.md
│   ├── opportunities.md
│   ├── planning.md
│   ├── quotations.md
│   ├── offers.md
│   ├── pricing.md
│   ├── baskets.md
│   ├── agreements.md
│   └── orders.md
├── sales_models/
│   ├── retail.md
│   ├── wholesale.md
│   ├── services.md
│   ├── subscriptions.md
│   ├── projects.md
│   ├── consignment.md
│   ├── commissions.md
│   ├── auctions.md
│   ├── marketplaces.md
│   ├── international.md
│   └── non_monetary.md
├── fulfilment/
│   ├── availability.md
│   ├── reservations.md
│   ├── delivery.md
│   ├── acceptance.md
│   ├── cancellations.md
│   ├── returns.md
│   ├── exchanges.md
│   └── warranties.md
├── integration/
│   ├── catalogue.md
│   ├── inventory.md
│   ├── invoicing.md
│   ├── receivables.md
│   ├── accounting.md
│   ├── costing.md
│   ├── taxation.md
│   ├── transport.md
│   ├── procurement.md
│   └── runtime.md
├── operations/
│   ├── configuration.md
│   ├── offline_operation.md
│   ├── concurrency.md
│   ├── recovery.md
│   ├── security.md
│   └── troubleshooting.md
└── verification/
    ├── invariants.md
    ├── conformance.md
    ├── performance.md
    └── readiness.md
```

Every implemented source file shall document its purpose, ownership, dependencies, inputs, outputs, invariants, failure semantics, security requirements and verification obligations.

### PART LVI — MANDATORY ARCHITECTURAL INVARIANTS

### 108\. Authority invariants

| ID      | Requirement                                              |
| ------- | -------------------------------------------------------- |
| SLS-001 | Ledger Core remains the sole financial posting authority |
| SLS-002 | Sales never maintains a competing financial ledger       |
| SLS-003 | Accounting owns financial recognition                    |
| SLS-004 | Invoicing owns billing and invoice records               |
| SLS-005 | Receivables owns debtor obligations                      |
| SLS-006 | Inventory owns physical stock movements                  |
| SLS-007 | Catalogue owns commercial offering definitions           |
| SLS-008 | Costing owns authoritative cost calculations             |
| SLS-009 | Taxation owns statutory tax calculations                 |
| SLS-010 | Settlement execution remains with its existing authority |
| SLS-011 | Workflow owns general workflow execution                 |
| SLS-012 | Security owns security enforcement                       |
| SLS-013 | Identity owns authoritative identity                     |
| SLS-014 | Database adapters own persistence mechanisms             |
| SLS-015 | Runtime owns execution infrastructure                    |
| SLS-016 | Offline Sync owns replication                            |
| SLS-017 | Events owns event transport                              |
| SLS-018 | No prohibited sibling-domain dependencies                |

### 109\. Commercial invariants

| ID      | Requirement                                               |
| ------- | --------------------------------------------------------- |
| SLS-019 | Every operation has verified scope                        |
| SLS-020 | Every commercial order has stable identity                |
| SLS-021 | Material amendments preserve revision history             |
| SLS-022 | Accepted terms remain historically reproducible           |
| SLS-023 | Mandatory approvals cannot be bypassed                    |
| SLS-024 | Approvals bind the applicable revision                    |
| SLS-025 | Rejected requests cannot silently proceed                 |
| SLS-026 | Quotations do not constitute recognised revenue           |
| SLS-027 | Orders do not automatically constitute recognised revenue |
| SLS-028 | Settlement does not automatically constitute revenue      |
| SLS-029 | Stock availability does not constitute reservation        |
| SLS-030 | Duplicate checkout cannot create duplicate sales          |
| SLS-031 | Partial fulfilment preserves outstanding obligations      |
| SLS-032 | Delivery and acceptance remain distinguishable            |
| SLS-033 | Commercial and financial states remain distinguishable    |
| SLS-034 | Returns reference the original commercial transaction     |
| SLS-035 | Returned quantity cannot exceed eligible quantity         |
| SLS-036 | Cancellation preserves completed fulfilment               |
| SLS-037 | Exchanges preserve original transaction evidence          |
| SLS-038 | Pricing uses authoritative results                        |
| SLS-039 | Monetary inputs use exact shared representations          |
| SLS-040 | Historical sales cannot be silently rewritten             |

### 110\. Security and resilience invariants

| ID      | Requirement                                               |
| ------- | --------------------------------------------------------- |
| SLS-041 | Safe Rust implementation                                  |
| SLS-042 | Verified organisation and Book isolation                  |
| SLS-043 | Authoritative approval evidence                           |
| SLS-044 | No client-supplied identity assertions accepted as proof  |
| SLS-045 | Idempotent sales commands                                 |
| SLS-046 | Concurrent revisions cannot silently overwrite each other |
| SLS-047 | No duplicate financial consequences                       |
| SLS-048 | Indeterminate outcomes require reconciliation             |
| SLS-049 | Failed updates preserve valid prior state                 |
| SLS-050 | Offline operations respect applicable authority           |
| SLS-051 | Confidential customer information remains protected       |
| SLS-052 | Commercial prices and terms respect visibility policies   |
| SLS-053 | Organisation failure remains isolated                     |
| SLS-054 | Historical evidence remains recoverable                   |
| SLS-055 | Resource consumption remains bounded                      |
| SLS-056 | No arbitrary permanent business capacity ceilings         |
| SLS-057 | No fabricated financial posting confirmations             |
| SLS-058 | No fabricated inventory reconciliation results            |
| SLS-059 | No placeholder implementation counts as readiness         |
| SLS-060 | Production readiness requires independent verification    |

### PART LVII — IMPLEMENTATION ROADMAP

### 111\. Ordered implementation programme

| Stage | Required implementation                         |
| ----- | ----------------------------------------------- |
| 1     | Complete repository governance inspection       |
| 2     | Audit existing sales-related implementations    |
| 3     | Reconcile Catalogue boundaries                  |
| 4     | Reconcile Inventory boundaries                  |
| 5     | Reconcile Invoicing boundaries                  |
| 6     | Reconcile Receivables boundaries                |
| 7     | Reconcile Accounting revenue recognition        |
| 8     | Reconcile existing POS implementation           |
| 9     | Approve domain authority matrix                 |
| 10    | Establish workspace crate                       |
| 11    | Implement foundation contracts                  |
| 12    | Implement verified execution context            |
| 13    | Implement policy resolution                     |
| 14    | Implement commercial profiles                   |
| 15    | Implement customer relationships                |
| 16    | Implement enquiries                             |
| 17    | Implement opportunities                         |
| 18    | Implement sales planning                        |
| 19    | Implement channel contracts                     |
| 20    | Implement quotations                            |
| 21    | Implement commercial offers                     |
| 22    | Implement negotiations                          |
| 23    | Integrate authoritative pricing                 |
| 24    | Integrate discount results                      |
| 25    | Implement baskets                               |
| 26    | Implement commercial agreements                 |
| 27    | Implement sales orders                          |
| 28    | Implement commercial commitments                |
| 29    | Integrate availability and reservations         |
| 30    | Implement immediate sales                       |
| 31    | Implement retail sales                          |
| 32    | Implement wholesale sales                       |
| 33    | Implement service sales                         |
| 34    | Integrate subscription billing                  |
| 35    | Implement project sales                         |
| 36    | Implement consignment sales                     |
| 37    | Implement commission contracts                  |
| 38    | Implement auction sales                         |
| 39    | Implement marketplace sales                     |
| 40    | Implement international sales                   |
| 41    | Implement intercompany sales                    |
| 42    | Implement non-monetary sales                    |
| 43    | Implement fulfilment                            |
| 44    | Integrate delivery                              |
| 45    | Implement acceptance                            |
| 46    | Implement amendments                            |
| 47    | Implement cancellations                         |
| 48    | Implement returns                               |
| 49    | Implement exchanges                             |
| 50    | Implement warranties                            |
| 51    | Implement after-sales operations                |
| 52    | Implement disputes                              |
| 53    | Implement loyalty integration contracts         |
| 54    | Implement commercial controls                   |
| 55    | Integrate approvals                             |
| 56    | Implement evidence preservation                 |
| 57    | Integrate Accounting and Invoicing              |
| 58    | Integrate Receivables and settlement outcomes   |
| 59    | Integrate Costing and Taxation                  |
| 60    | Implement reconciliation                        |
| 61    | Integrate durable persistence                   |
| 62    | Implement operational queries                   |
| 63    | Integrate Events                                |
| 64    | Implement offline operation                     |
| 65    | Integrate synchronisation and federation        |
| 66    | Implement concurrency and recovery              |
| 67    | Implement interoperability and migration        |
| 68    | Execute independent conformance tests           |
| 69    | Execute performance benchmarks                  |
| 70    | Complete documentation and readiness assessment |

The implementation programme shall prioritise a verified immediate-sale vertical slice before expanding into advanced commercial models.

That vertical slice must demonstrate commercial confirmation, inventory fulfilment where applicable, financial recognition, authoritative posting and continuous reporting.

### PART LVIII — D4 DESIGN READINESS

### 112\. Proposed acceptance gates

Sales design acceptance checklist

### 0 / 40

### 0%

Repository governance reconciled

Existing sales-related implementations audited

Domain authority matrix approved

Ledger Core independence established

Exact monetary contracts reconciled

Catalogue integration specified

Inventory integration specified

Invoicing integration specified

Receivables integration specified

Accounting recognition semantics reconciled

Existing POS integration reconciled

Commercial profiles specified

Customer relationship model specified

Quotation lifecycle specified

Pricing and discount boundaries specified

Sales basket semantics specified

Commercial agreements specified

Sales order lifecycle specified

Availability and reservation semantics specified

Immediate-sale execution specified

Retail and wholesale profiles specified

Service and subscription integration specified

Project and contract sales specified

International sales specified

Fulfilment and acceptance specified

Return and exchange semantics specified

Approval controls specified

Evidence preservation specified

Persistence contracts specified

Offline authority specified

Concurrency invariants specified

Recovery semantics specified

Security threat model specified

Interoperability contracts specified

Migration requirements specified

Financial conformance scenarios specified

Performance verification specified

Independent design review completed

Repository dependency reconciliation completed

Formal D4 assessment completed

Reset checklist

This is a proposed design acceptance instrument, not a measured or independently certified D4 rating.

### PART LIX — COMPLETE COMMERCIAL ECOSYSTEM

### 113\. Procurement, Inventory and Sales

### Catalogue

Defines products, services and commercial offerings

### Procurement

Acquires goods, services and resources

### Inventory

Manages physical resources and availability

### Sales

Manages commercial acquisition by customers and seller fulfilment obligations

Payables

Receivables

Invoicing

Costing

Taxation

Treasury

### Accounting

Determines financial recognition and measurement

### Ledger Core

One authoritative financial truth

### Reporting · Analytics · Intelligence

Continuous financial and operational visibility

This is a conceptual commercial ecosystem. Service-only transactions and other non-inventory sales need not pass through physical Inventory or Procurement operations.

### 114\. What Sales adds to Vimbai

| Capability                        | Impact                                        |
| --------------------------------- | --------------------------------------------- |
| Customer commercial relationships | Structured selling activities                 |
| Sales opportunities               | Commercial pipeline management                |
| Quotations                        | Traceable offers                              |
| Sales orders                      | Authoritative commercial commitments          |
| Multi-channel selling             | Shared commercial infrastructure              |
| Retail sales                      | Everyday trading                              |
| Wholesale sales                   | Bulk commercial operations                    |
| Service sales                     | Commercial service management                 |
| Project sales                     | Milestone-based commercial execution          |
| Subscription integration          | Recurring commercial relationships            |
| International sales               | Cross-border commerce                         |
| Returns and exchanges             | Complete after-sales lifecycle                |
| Offline sales                     | Operation in disconnected environments        |
| Federation                        | Independent buyer and seller interoperability |
| Continuous financial integration  | Immediate financial visibility                |
| Historical evidence               | Reproducible commercial decisions             |

### PART LX — REPOSITORY VERIFICATION STATUS

### 115\. Completed inspection and outstanding work

| Inspection                              | Status                              |
| --------------------------------------- | ----------------------------------- |
| Actual repository access                | Successful                          |
| Commit pinned                           | Verified                            |
| Complete domains inventory              | Verified — 327 entries              |
| Sales directory absence                 | Verified                            |
| Procurement design existence            | Verified                            |
| Catalogue design existence              | Verified                            |
| Inventory design existence              | Verified                            |
| Invoicing source                        | Selected opening sections inspected |
| Discount implementation                 | Opening section inspected           |
| Subscription billing implementation     | Opening section inspected           |
| Receivables sales ledger                | Opening section inspected           |
| Revenue recognition implementation      | Opening section inspected           |
| Existing POS implementation             | Opening section inspected           |
| Catalogue design                        | Opening section inspected           |
| Inventory design                        | Opening section inspected           |
| Invoicing design                        | Opening section inspected           |
| Receivables design                      | Opening section inspected           |
| Complete sibling design reconciliation  | Pending                             |
| Complete source and consumer audit      | Pending                             |
| Current workspace manifest verification | Pending                             |
| Full governance and ADR inspection      | Pending                             |
| Compilation and testing                 | Not executed                        |
| Repository modifications                | None                                |
| Formal D4 assessment                    | Not established                     |

The proposed Sales structure is grounded in the verified repository inventory and inspected source sections. It is not a claim that every existing commercial implementation has been audited.

The principal implementation blockers identified are:

* Revenue allocation and recognition behaviour within Accounting.

* Fixed retrieval limits and reconciliation semantics within Receivables.

* Hardcoded commercial subscription pricing within Invoicing.

* Currency-independent rounding assumptions.

* Incomplete inventory reconciliation within the existing POS implementation.

* Catalogue and Inventory remaining design-only components at the inspected commit.

These must be resolved within their respective authoritative components.

### PART LXI — PERMANENT ARCHITECTURAL MANDATE

### 116\. Final specification

The `domains/sales/` crate shall become Vimbai's universal commercial sales authority.

It shall manage commercial transactions from initial customer enquiry through quotations, negotiations, accepted offers, sales orders, fulfilment, delivery, acceptance, returns and commercial closure.

It shall support individuals, households, communities, informal traders, sole traders, companies, cooperatives, governments and international organisations.

It shall operate across supported industries, jurisdictions, currencies, commercial channels, hardware environments and connectivity conditions.

It shall be extensible, deterministic, secure, concurrent, resilient, recoverable and independently verifiable.

Adding another Book type, commercial model, industry or jurisdiction shall ordinarily require extending the relevant configuration, policies, profiles and integration contracts rather than rewriting the Sales engine.

Catalogue defines. Procurement acquires. Inventory manages resources. Sales sells. Invoicing bills. Receivables manages customer obligations. Accounting determines financial recognition. Ledger Core preserves financial truth.

One universal commercial sales infrastructure.

One authoritative financial engine.

No duplication. No competing financial ledger. No arbitrary business capacity ceilings.


## Marketplace parent order and seller commitments

### Ownership

This file owns scoped parent-order aggregation of qualified seller lines.

### Does not own

This file does not own fulfilment by sellers, funds movement or expanding visibility.

### Invariants

Partition parent line into authorized seller-specific commitments. Count only accepted seller outcomes linked to exact line and scope. Preserve each remainder and keep seller-specific views under own authority. A financial outcome for one seller is not a confirmation for others.

### Integration

~~~text
Approved parent order and seller-specific receipts
   ↓
Marketplace parent order and seller commitments
   ↓
Sales parent and scoped seller views
~~~

### Scalability

Page seller partitions at one cut; missing partition means incomplete.

### Determinism

Use scoped line and seller IDs, unit and origin.

### Resource safety

Do not expose adjacent seller data.

### Errors

SellerBindingMismatch, PartitionIncomplete, ScopeDenied.

### Serialization

Parent and seller line IDs, exact acceptance/remainder and coverage.

### Testing

**Proposed; NotRun.** Split 10 as A6/B4; A accepts 5 and B 2, so 7 accepted and 3 remain without exposing other seller detail.
