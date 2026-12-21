Worked for 1m 7s

### VIMBAI — Universal Procurement Infrastructure

### Comprehensive design specification for `domains/procurement/`

| Document property       | Specification                                                                   |
| ----------------------- | ------------------------------------------------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                                                          |
| Proposed directory      | rust/crates/domains/procurement/                                                |
| Proposed package        | vimbai_service_procurement                                                      |
| Design document         | PROCUREMENT-DESIGN.md                                                           |
| Architectural layer     | Business domains                                                                |
| Implementation language | Safe Rust                                                                       |
| Target design readiness | D4                                                                              |
| Deployment              | Offline, local, self-hosted, cloud, distributed and federated                   |
| Operational scope       | Worldwide procurement                                                           |
| Architecture            | Modular, extensible, concurrent, resilient, secure and independently verifiable |

The Procurement crate shall become Vimbai's authoritative business domain for managing the acquisition of goods, services, works, assets, commodities and other resources.

It shall support everything from an individual purchasing household supplies to a multinational organisation managing international suppliers, competitive tenders, contractual commitments and complex procurement programmes.

The fundamental architectural principle shall be:

One procurement infrastructure. Universal purchasing capabilities. Independent financial authority. Complete procurement traceability. No duplication of Ledger Core or other authoritative crates.

### PART I — REPOSITORY VERIFICATION

### 1\. Actual repository inspection

I accessed the actual Vimbai repository through the Repository Manager and retrieved all four pages of the current domains directory inventory.

| Property                 | Verified result                          |
| ------------------------ | ---------------------------------------- |
| Inspected commit         | 7582ff89b0397721d77c69521b666d8b2117b60e |
| Domain directory entries | 325                                      |
| domains/procurement/     | Not present                              |
| domains/inventory/       | Design document present                  |
| domains/catalogue/       | Design document present                  |
| domains/payables/        | Existing Rust implementation and design  |
| domains/budgeting/       | Existing Rust implementation and design  |
| domains/accounting/      | Existing Rust implementation and design  |
| domains/workflow/        | Existing Rust implementation and design  |

[View the repository at the inspected commit](https://github.com/Benwellonedge28/Vimbai/tree/7582ff89b0397721d77c69521b666d8b2117b60e/rust/crates/domains?utm_source=chatgpt.com).

Procurement shall therefore be introduced as a new specialist domain, consolidating applicable purchasing responsibilities without replacing the existing financial implementations.

### 2\. Existing relevant domain structure

The following relevant directories and files were verified in the repository:

```text
rust/crates/domains/
├── accounting/
│   ├── ACCOUNTING-DESIGN.md
│   ├── Cargo.toml
│   └── src/
│       ├── accruals.rs
│       ├── aged_payables.rs
│       ├── bookkeeping.rs
│       ├── document_currency.rs
│       ├── expenses.rs
│       ├── facts.rs
│       ├── ledger_book.rs
│       ├── stock_adjustments.rs
│       └── subsidiary_journals.rs
├── assets/
│   ├── ASSETS-DESIGN.md
│   └── src/
│       ├── fixed_assets.rs
│       ├── fixed_assets_register.rs
│       └── inventory.rs
├── budgeting/
│   ├── BUDGETING-DESIGN.md
│   └── src/
│       ├── appropriation_control.rs
│       ├── budget_register.rs
│       └── master_budget.rs
├── catalogue/
│   └── CATALOGUE-DESIGN.md
├── compliance/
├── costing/
├── environmental/
├── finance/
│   └── src/
│       └── trade_finance.rs
├── inventory/
│   └── INVENTORY-DESIGN.md
├── invoicing/
├── payables/
│   ├── PAYABLES-DESIGN.md
│   ├── Cargo.toml
│   └── src/
│       ├── expenses.rs
│       ├── lib.rs
│       └── purchases_ledger.rs
├── reporting/
├── risk/
├── security/
├── taxation/
├── transport/
│   └── TRANSPORT-DESIGN.md
├── treasury/
└── workflow/
    ├── WORKFLOW-DESIGN.md
    └── src/
        ├── orchestration.rs
        └── workflow.rs
```

This is a selected extract of the actual repository inventory, not a proposed structure.

The existing purchases ledger, budget controls, inventory design, catalogue design and accounting implementations are particularly important to the Procurement architecture.

### 3\. Existing implementation findings

I inspected relevant source files and the opening sections of the existing Inventory, Catalogue and Payables design documents.

### 3.1 Purchases ledger

Existing file:

[`domains/payables/src/purchases_ledger.rs`](https://github.com/Benwellonedge28/Vimbai/blob/7582ff89b0397721d77c69521b666d8b2117b60e/rust/crates/domains/payables/src/purchases_ledger.rs?utm_source=chatgpt.com)

The existing implementation manages creditor transactions, creditor balances, control accounts and reconciliation.

It already uses:

```rust
use vimbai_common::Money;
use vimbai_common::ledger::replayed_balances;
use vimbai_store::{
    BookScope,
    Graph,
    Records,
    StoreError,
    CREDITOR_TRANSACTION,
};
```

Procurement shall reuse the existing Payables authority through application orchestration.

It shall not establish another purchases ledger.

The inspected implementation also contains behaviours requiring reconciliation before production integration:

| Existing behaviour                                    | Required action                                                 |
| ----------------------------------------------------- | --------------------------------------------------------------- |
| Creditor transactions retrieved with a limit of 2,000 | Introduce complete, scalable retrieval through the owning crate |
| Unknown transaction types can move no balance         | Require explicit supported transaction semantics                |
| Discount transactions can have no balance effect      | Reconcile discount treatment with Payables and Accounting       |
| Reconciliation uses a tolerance below one cent        | Establish applicable exact monetary reconciliation policies     |

These corrections belong to Payables, not Procurement.

### 3.2 Budget and appropriation controls

Existing file:

[`domains/budgeting/src/appropriation_control.rs`](https://github.com/Benwellonedge28/Vimbai/blob/7582ff89b0397721d77c69521b666d8b2117b60e/rust/crates/domains/budgeting/src/appropriation_control.rs?utm_source=chatgpt.com)

The existing implementation maintains:

* Approved amounts.

* Committed amounts.

* Spent amounts.

* Available amounts.

* Commitment releases.

* Refunds.

Its documented available-budget calculation is:

Available=Approved-Committed-Spent

This is directly relevant to procurement commitments.

However, the existing implementation explicitly preserves legacy behaviour allowing committed amounts to become negative when spending exceeds the commitment. Its monetary input parser also accepts floating-point JSON numbers and defaults missing amounts to zero.

These behaviours must be reconciled in Budgeting before Procurement relies on them for authoritative expenditure control.

Procurement shall request budget reservation, commitment, release and consumption operations. It shall not maintain an independent authoritative budget balance.

### 3.3 Accounting and subsidiary journals

Existing file:

[`domains/accounting/src/subsidiary_journals.rs`](https://github.com/Benwellonedge28/Vimbai/blob/7582ff89b0397721d77c69521b666d8b2117b60e/rust/crates/domains/accounting/src/subsidiary_journals.rs?utm_source=chatgpt.com)

The existing implementation already handles business documents, vendor bills, purchases journals and their associated financial entries.

The source documents several legacy behaviours that require reconciliation, including fixed account codes, purchase-return posting treatment and payable views that do not track amounts paid against individual documents.

Procurement must not reproduce these accounting rules.

Instead, it shall provide verified procurement facts to Accounting, which shall determine the applicable recognition and posting treatment.

### 3.4 Inventory

The existing `INVENTORY-DESIGN.md` establishes Inventory as the operational stock authority.

Procurement shall own purchasing requirements, orders and supplier fulfilment obligations.

Inventory shall own physical stock receipt, storage, movements, quantities, reservations, consumption and disposal.

### 3.5 Catalogue

The existing `CATALOGUE-DESIGN.md` establishes Catalogue as the product, service and commercial offering definition authority.

Procurement shall reference catalogue items and supplier-specific commercial offers without creating a second product catalogue.

### 3.6 Workflow

Existing file:

[`domains/workflow/src/workflow.rs`](https://github.com/Benwellonedge28/Vimbai/blob/7582ff89b0397721d77c69521b666d8b2117b60e/rust/crates/domains/workflow/src/workflow.rs?utm_source=chatgpt.com)

The existing workflow implementation manages definitions, instances, tasks, approvals and rejection routes.

One important documented behaviour is that a rejected task without an explicit rejection route can proceed through its ordinary next steps.

That behaviour must be reconciled before the workflow engine is used for sensitive procurement approvals.

Procurement shall define its business approval requirements but shall not implement a second general-purpose workflow engine.

### PART II — UNIVERSAL PROCUREMENT ARCHITECTURE

### 4\. Operational scope

Vimbai Procurement shall support the complete acquisition lifecycle across formal and informal economies.

| User or institution        | Procurement capabilities                                        |
| -------------------------- | --------------------------------------------------------------- |
| Individual                 | Personal purchases, shopping requirements and price comparisons |
| Household                  | Shared purchasing plans and household supplies                  |
| Community                  | Collective purchasing and community projects                    |
| Sole trader                | Supplier purchases and stock replenishment                      |
| Retailer                   | Merchandise purchasing and supplier management                  |
| Manufacturer               | Raw materials, machinery and production supplies                |
| Farmer                     | Seeds, fertilisers, equipment and agricultural inputs           |
| Transport operator         | Fuel, tyres, spare parts and maintenance services               |
| Construction company       | Materials, subcontractors and equipment hire                    |
| Hospital                   | Medical supplies, equipment and contracted services             |
| Educational institution    | Educational materials, equipment and services                   |
| Mining company             | Industrial equipment, consumables and contracted works          |
| Financial institution      | Technology, professional services and operational supplies      |
| Government                 | Public procurement, tenders and expenditure commitments         |
| Humanitarian organisation  | Emergency procurement and relief supplies                       |
| Multinational company      | Centralised and decentralised international procurement         |
| International organisation | Multi-jurisdictional procurement programmes                     |

The same underlying procurement architecture shall support these environments through configuration, policies, capability profiles and applicable reference datasets.

### 5\. Complete procurement lifecycle

01

Identify purchasing requirement

02

Plan procurement

03

Verify budget availability

04

Create purchase requisition

05

Obtain applicable approval

06

Identify qualified suppliers

07

Request quotations or tenders

08

Evaluate commercial offers

09

Negotiate and award

10

Establish contractual commitment

11

Issue purchase order

12

Monitor supplier fulfilment

13

Receive goods, services or works

14

Inspect and accept delivery

15

Match invoice against procurement evidence

16

Submit verified facts to financial authorities

17

Monitor settlement and reconciliation

18

Evaluate supplier performance

19

Close procurement operation

Not every purchase requires every stage.

An individual buying groceries should not be forced through a corporate tendering process. A government purchasing infrastructure must not bypass mandatory procurement controls.

### 6\. Procurement operating models

| Model                     | Description                                            |
| ------------------------- | ------------------------------------------------------ |
| Direct purchasing         | Purchase from an identified supplier                   |
| Request-based purchasing  | Purchase following an approved requisition             |
| Competitive purchasing    | Comparison of multiple supplier offers                 |
| Open tendering            | Publicly accessible competitive procurement            |
| Restricted tendering      | Participation by eligible suppliers                    |
| Framework purchasing      | Orders against approved framework agreements           |
| Blanket purchasing        | Repeated purchases under an approved arrangement       |
| Emergency procurement     | Expedited purchasing with applicable controls          |
| Centralised procurement   | Purchasing through a central authority                 |
| Decentralised procurement | Purchasing through authorised departments              |
| Collaborative procurement | Multiple participants purchasing collectively          |
| International procurement | Cross-border acquisition                               |
| Project procurement       | Purchasing associated with projects                    |
| Subscription procurement  | Recurring acquisition of services                      |
| Consignment procurement   | Acquisition under consignment arrangements             |
| Just-in-time procurement  | Purchasing aligned with operational demand             |
| Public procurement        | Purchasing under applicable public-sector requirements |

Procurement methods shall be extensible and policy-driven.

### PART III — RESPONSIBILITY BOUNDARIES

### 7\. Architectural separation

Catalogue

Inventory

Budgeting

Reference Data

Jurisdiction

Capabilities

### Procurement

Demand · Sourcing · Suppliers · Tendering · Purchasing · Commitments · Fulfilment · Matching

### Application orchestration

Coordinates independent domain authorities

Accounting

Payables

Taxation

Costing

Assets

Treasury

### Ledger Core

Sole authoritative financial posting and integrity engine

This diagram represents logical interactions, not permission for direct domain-to-domain Rust dependencies.

### 8\. Authority matrix

| Component        | Responsibility retained                                     |
| ---------------- | ----------------------------------------------------------- |
| Procurement      | Purchasing lifecycle and commercial acquisition commitments |
| Catalogue        | Product and service definitions                             |
| Inventory        | Physical stock quantities and movements                     |
| Accounting       | Financial recognition and accounting treatment              |
| Ledger Core      | Authoritative financial posting                             |
| Ledger Services  | Ledger reading and reconciliation                           |
| Payables         | Supplier financial obligations and creditor accounts        |
| Budgeting        | Budget availability, reservation and expenditure control    |
| Costing          | Authoritative cost calculations and allocation              |
| Assets           | Asset registration, depreciation and lifecycle              |
| Taxation         | Tax determination and statutory treatment                   |
| Treasury         | Cash availability and financial liquidity                   |
| Payments         | Settlement execution and payment status                     |
| Finance          | Financing and trade-finance instruments                     |
| Liabilities      | Financial liability semantics                               |
| Risk             | Authoritative risk assessment                               |
| Compliance       | Regulatory compliance assessment                            |
| Audit            | Independent audit engagements                               |
| Environmental    | Environmental measurements and accounting                   |
| Transport        | Transportation and logistics operations                     |
| Workflow         | Workflow execution and approval routing                     |
| Automation       | General-purpose automation                                  |
| Documents        | Document storage and lifecycle                              |
| Identity         | Authoritative identity and verification                     |
| Security         | Security policies and enforcement                           |
| Access Control   | RBAC and ABAC                                               |
| Tenancy          | Organisation and Book isolation                             |
| Reference Data   | Versioned reference dataset management                      |
| Capabilities     | Operational capability availability                         |
| Intelligence     | General-purpose recommendations and reasoning               |
| Runtime          | Execution, scheduling and resource management               |
| Database adapter | Durable persistence and transactions                        |
| Offline Sync     | Replication and synchronisation                             |
| Events           | Event transport                                             |
| Notifications    | Notification delivery                                       |
| Reporting        | General-purpose reporting infrastructure                    |

### 9\. Prohibited responsibilities

Procurement shall never become a second:

* Financial ledger or accounting engine.

* Supplier creditor ledger or payment engine.

* Inventory movement or warehouse management engine.

* Budgeting or costing engine.

* General-purpose contract language or workflow engine.

* Identity, security or compliance engine.

* Database, distributed consensus or replication engine.

* Product catalogue, transport or asset management engine.

### PART IV — COMPLETE PROPOSED DIRECTORY STRUCTURE

### 10\. Master crate structure

```text
rust/crates/domains/procurement/
├── Cargo.toml
├── README.md
├── AGENTS.md
├── PROCUREMENT-DESIGN.md
├── PROCUREMENT-CONTRACT.md
├── RESPONSIBILITY-BOUNDARIES.md
├── AUTHORITY-MATRIX.md
├── DEPENDENCY-POLICY.md
├── DOMAIN-MODEL.md
├── LIFECYCLE.md
├── PROCUREMENT-POLICY.md
├── SUPPLIER-POLICY.md
├── SOURCING-POLICY.md
├── TENDERING-POLICY.md
├── APPROVAL-POLICY.md
├── COMMITMENT-POLICY.md
├── MATCHING-POLICY.md
├── OFFLINE-POLICY.md
├── CONCURRENCY-POLICY.md
├── SECURITY.md
├── PRIVACY.md
├── INTEROPERABILITY.md
├── COMPATIBILITY.md
├── PERFORMANCE.md
├── RECOVERY.md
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
│   ├── requirements/
│   ├── planning/
│   ├── requisitions/
│   ├── suppliers/
│   ├── qualification/
│   ├── sourcing/
│   ├── quotations/
│   ├── tenders/
│   ├── evaluation/
│   ├── negotiations/
│   ├── awards/
│   ├── agreements/
│   ├── purchase_orders/
│   ├── commitments/
│   ├── purchasing/
│   ├── fulfilment/
│   ├── receiving/
│   ├── inspection/
│   ├── acceptance/
│   ├── matching/
│   ├── returns/
│   ├── cancellations/
│   ├── disputes/
│   ├── claims/
│   ├── commercial_terms/
│   ├── international/
│   ├── public_procurement/
│   ├── collaborative/
│   ├── sustainable/
│   ├── supplier_performance/
│   ├── supply_risk/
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
├── schemas/
├── configuration/
├── fixtures/
├── tests/
├── benches/
├── examples/
├── verification/
├── evidence/
└── docs/
```

This is a proposed target structure, not an inventory of existing Procurement files. Modules shall be introduced when their responsibilities are implemented and verified, not as empty placeholders.

### PART V — FOUNDATION AND CONTEXT

### 11\. Foundation directory

```text
src/foundation/
├── mod.rs
├── identifiers.rs
├── types.rs
├── errors.rs
├── result.rs
├── invariants.rs
├── references.rs
├── revision.rs
├── quantities.rs
├── monetary_inputs.rs
├── temporal_inputs.rs
└── contracts/
    ├── mod.rs
    ├── command.rs
    ├── query.rs
    ├── repository.rs
    ├── evidence.rs
    └── operation_outcome.rs
```

Existing common monetary, identifier, calendar and measurement primitives shall be reused.

### 12\. Core domain entities

| Entity                 | Responsibility                                     |
| ---------------------- | -------------------------------------------------- |
| ProcurementRequirement | Identified purchasing need                         |
| ProcurementPlan        | Planned acquisition activities                     |
| PurchaseRequisition    | Formal request to acquire resources                |
| SupplierRelationship   | Procurement-specific supplier relationship         |
| SupplierQualification  | Eligibility and qualification evidence             |
| SourcingRequest        | Supplier discovery and selection request           |
| Quotation              | Supplier commercial offer                          |
| Tender                 | Competitive procurement opportunity                |
| Bid                    | Supplier submission                                |
| Evaluation             | Assessment against approved criteria               |
| ProcurementAward       | Authorised supplier selection                      |
| ProcurementAgreement   | Procurement-specific contractual arrangement       |
| PurchaseOrder          | Authorised purchasing instruction                  |
| CommitmentReference    | Reference to authoritative budget commitment       |
| FulfilmentSchedule     | Supplier delivery obligations                      |
| ReceiptEvidence        | Evidence of received resources                     |
| AcceptanceDecision     | Decision to accept or reject fulfilment            |
| InvoiceMatch           | Reconciliation of procurement and invoice evidence |
| ReturnAuthorisation    | Approved return of purchased resources             |
| ProcurementDispute     | Procurement-related disagreement                   |
| ProcurementCase        | End-to-end acquisition record                      |

### 13\. Context directory

```text
src/context/
├── mod.rs
├── procurement_context.rs
├── book_context.rs
├── organisation_context.rs
├── department_context.rs
├── project_context.rs
├── funding_context.rs
├── jurisdiction_context.rs
├── currency_context.rs
├── supplier_context.rs
├── authority_context.rs
├── reference_snapshot.rs
└── validation.rs
```

Every operation shall have an immutable, verified execution context.

A global mutable selected Book must not determine the authority of concurrent procurement operations.

### PART VI — PROCUREMENT POLICIES AND PROFILES

### 14\. Policies directory

```text
src/policies/
├── mod.rs
├── policy.rs
├── policy_reference.rs
├── policy_version.rs
├── applicability.rs
├── procurement_method.rs
├── expenditure_controls.rs
├── supplier_eligibility.rs
├── competition_requirements.rs
├── quotation_requirements.rs
├── approval_requirements.rs
├── emergency_requirements.rs
├── matching_tolerances.rs
├── exceptions.rs
└── resolution.rs
```

The procurement policy shall determine applicable business requirements using verified context and approved configuration.

Statutory interpretation remains with Compliance and other applicable authorities.

### 15\. Profiles directory

```text
src/profiles/
├── mod.rs
├── profile.rs
├── profile_registry.rs
├── capability_requirements.rs
├── configuration.rs
├── validation.rs
├── personal/
│   ├── mod.rs
│   └── simplified_purchasing.rs
├── household/
│   ├── mod.rs
│   └── shared_purchasing.rs
├── community/
│   ├── mod.rs
│   └── collective_purchasing.rs
├── commercial/
│   ├── mod.rs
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

These profiles configure shared procurement functionality rather than implement independent procurement engines.

Adding another Book type shall require adapting its profile and capability bindings, not rewriting Procurement.

### PART VII — REQUIREMENTS AND PROCUREMENT PLANNING

### 16\. Requirements directory

```text
src/requirements/
├── mod.rs
├── requirement.rs
├── requirement_line.rs
├── specification.rs
├── quantity_requirement.rs
├── service_requirement.rs
├── works_requirement.rs
├── asset_requirement.rs
├── delivery_requirement.rs
├── priority.rs
├── justification.rs
├── consolidation.rs
├── dependencies.rs
└── validation.rs
```

Requirements may originate from users, approved operational plans, inventory replenishment signals, projects, maintenance requests or authorised automation.

Procurement shall not independently calculate authoritative inventory demand or manufacturing requirements.

### 17\. Planning directory

```text
src/planning/
├── mod.rs
├── procurement_plan.rs
├── plan_line.rs
├── annual_plan.rs
├── rolling_plan.rs
├── project_plan.rs
├── demand_consolidation.rs
├── procurement_schedule.rs
├── sourcing_strategy.rs
├── estimated_expenditure.rs
├── funding_reference.rs
├── lead_time_inputs.rs
├── milestones.rs
├── contingency.rs
├── plan_revision.rs
└── validation.rs
```

### 18\. Planning capabilities

| Capability                   | Purpose                                   |
| ---------------------------- | ----------------------------------------- |
| Annual procurement planning  | Planned institutional acquisition         |
| Rolling procurement planning | Continuous purchasing requirements        |
| Demand consolidation         | Combine compatible requirements           |
| Procurement scheduling       | Determine intended purchasing dates       |
| Funding association          | Link purchases to approved funding        |
| Lead-time planning           | Account for supplier fulfilment periods   |
| Procurement milestones       | Monitor acquisition progress              |
| Contingency planning         | Prepare alternative sourcing arrangements |

Procurement plans shall not automatically become financial commitments.

### PART VIII — PURCHASE REQUISITIONS

### 19\. Requisitions directory

```text
src/requisitions/
├── mod.rs
├── requisition.rs
├── requisition_line.rs
├── creation.rs
├── amendment.rs
├── submission.rs
├── withdrawal.rs
├── consolidation.rs
├── splitting.rs
├── conversion.rs
├── cancellation.rs
├── validation.rs
├── status.rs
└── controls/
    ├── mod.rs
    ├── duplicate_requirement.rs
    ├── funding_requirement.rs
    ├── specification_check.rs
    ├── approval_requirement.rs
    └── quantity_check.rs
```

### 20\. Requisition lifecycle

```text
Draft
  └── Submitted
      ├── Under review
      │   ├── Returned for amendment
      │   ├── Rejected
      │   └── Approved
      │       ├── Sourcing
      │       ├── Partially converted
      │       └── Fully converted
      ├── Withdrawn
      └── Cancelled
```

Approval shall bind the applicable requisition revision.

Material amendments shall invalidate or require reconsideration of previous approvals according to approved policy.

### PART IX — SUPPLIER MANAGEMENT

### 21\. Suppliers directory

```text
src/suppliers/
├── mod.rs
├── supplier_reference.rs
├── supplier_relationship.rs
├── supplier_registration.rs
├── supplier_classification.rs
├── supplier_status.rs
├── supplier_contacts.rs
├── supplier_locations.rs
├── supplier_capabilities.rs
├── supplier_offerings.rs
├── supplier_terms.rs
├── preferred_supplier.rs
├── approved_supplier.rs
├── supplier_suspension.rs
├── supplier_reinstatement.rs
└── relationships/
    ├── mod.rs
    ├── organisation_relationship.rs
    ├── purchasing_relationship.rs
    ├── parent_supplier_reference.rs
    ├── subcontractor_reference.rs
    └── related_party_reference.rs
```

Procurement shall own the purchasing relationship with a supplier.

Legal identity, beneficial ownership verification and authoritative identity records shall remain with their existing authorities.

Supplier bank details shall be referenced through authorised financial and identity interfaces rather than independently duplicated.

### 22\. Supplier qualification directory

```text
src/qualification/
├── mod.rs
├── qualification.rs
├── qualification_profile.rs
├── eligibility_criteria.rs
├── application.rs
├── assessment.rs
├── supporting_evidence.rs
├── certification_reference.rs
├── licence_reference.rs
├── insurance_reference.rs
├── financial_capacity_reference.rs
├── technical_capacity.rs
├── delivery_capacity.rs
├── compliance_reference.rs
├── expiry.rs
├── requalification.rs
├── suspension.rs
└── decision.rs
```

Supplier qualification must support:

| Dimension             | Evidence                                          |
| --------------------- | ------------------------------------------------- |
| Legal eligibility     | Verified registration and applicable licences     |
| Technical capability  | Relevant skills and equipment                     |
| Financial capacity    | Approved financial assessment                     |
| Delivery capacity     | Ability to fulfil requirements                    |
| Quality               | Applicable certifications and historical evidence |
| Regulatory compliance | Authoritative compliance decisions                |
| Sustainability        | Applicable environmental and social evidence      |
| Insurance             | Verified coverage where required                  |
| Conflicts of interest | Declared and assessed relationships               |

### PART X — SOURCING AND QUOTATIONS

### 23\. Sourcing directory

```text
src/sourcing/
├── mod.rs
├── sourcing_request.rs
├── sourcing_strategy.rs
├── supplier_discovery.rs
├── supplier_shortlist.rs
├── market_engagement.rs
├── request_for_information.rs
├── request_for_quotation.rs
├── request_for_proposal.rs
├── invitation.rs
├── clarification.rs
├── response_window.rs
├── sourcing_decision.rs
└── methods/
    ├── mod.rs
    ├── direct_sourcing.rs
    ├── competitive_sourcing.rs
    ├── restricted_sourcing.rs
    ├── framework_sourcing.rs
    ├── emergency_sourcing.rs
    └── extensible_method.rs
```

### 24\. Quotations directory

```text
src/quotations/
├── mod.rs
├── quotation.rs
├── quotation_line.rs
├── quotation_request.rs
├── submission.rs
├── revision.rs
├── validity_period.rs
├── commercial_offer.rs
├── alternative_offer.rs
├── quantity_breaks.rs
├── delivery_terms.rs
├── price_comparison.rs
├── currency_comparison.rs
├── withdrawal.rs
└── validation.rs
```

### 25\. Commercial offer comparison

### Illustrative supplier comparison

Hypothetical offers in the same currency, excluding taxes.

Required quantity

### 100 units

Item costIncluding freight

Supplier C

### $1,060.00

$10.20 per unit · $40 freight · 5 days delivery

Supplier A

### $1,100.00

$10.00 per unit · $100 freight · 7 days delivery

Supplier B

### $1,150.00

$9.50 per unit · $200 freight · 14 days delivery

Lowest illustrative cost: Supplier C. Final selection may also depend on quality, eligibility, delivery and approved evaluation criteria.

The actual implementation shall use exact monetary arithmetic rather than the illustrative calculator's numeric representation.

Procurement shall consume authoritative costing, currency conversion and taxation results when comparing complex offers.

### PART XI — TENDER MANAGEMENT

### 26\. Tender directory

```text
src/tenders/
├── mod.rs
├── tender.rs
├── tender_lot.rs
├── tender_method.rs
├── tender_schedule.rs
├── tender_conditions.rs
├── publication.rs
├── invitation.rs
├── amendment.rs
├── clarification.rs
├── deadline.rs
├── extension.rs
├── cancellation.rs
├── status.rs
│
├── submissions/
│   ├── mod.rs
│   ├── bid.rs
│   ├── bid_line.rs
│   ├── technical_submission.rs
│   ├── financial_submission.rs
│   ├── alternative_submission.rs
│   ├── submission_receipt.rs
│   ├── revision.rs
│   ├── withdrawal.rs
│   └── validation.rs
│
├── sealed_bids/
│   ├── mod.rs
│   ├── confidentiality_policy.rs
│   ├── sealed_submission_reference.rs
│   ├── opening_authorisation.rs
│   ├── opening_schedule.rs
│   ├── opening_record.rs
│   └── integrity_evidence.rs
│
├── opening/
│   ├── mod.rs
│   ├── opening_session.rs
│   ├── participant_reference.rs
│   ├── attendance.rs
│   ├── opening_decision.rs
│   └── opening_evidence.rs
│
└── challenges/
    ├── mod.rs
    ├── challenge.rs
    ├── clarification_request.rs
    ├── review_reference.rs
    ├── suspension_reference.rs
    └── resolution.rs
```

### 27\. Tendering requirements

Tendering shall support single-stage and multi-stage processes, technical and financial envelopes, multiple lots, alternative offers, prequalification, framework awards, consortium bids and approved electronic auction processes.

The system shall enforce applicable confidentiality and submission deadlines.

Sealed bids must not become accessible merely because a database administrator or ordinary procurement officer requests them through an application interface.

Cryptographic sealing and key management remain with the existing security authorities.

### PART XII — EVALUATION, NEGOTIATION AND AWARDS

### 28\. Evaluation directory

```text
src/evaluation/
├── mod.rs
├── evaluation.rs
├── evaluation_plan.rs
├── evaluation_criteria.rs
├── criteria_version.rs
├── weighting.rs
├── eligibility_check.rs
├── technical_evaluation.rs
├── commercial_evaluation.rs
├── financial_evaluation.rs
├── delivery_evaluation.rs
├── quality_evaluation.rs
├── sustainability_evaluation.rs
├── evaluator_reference.rs
├── individual_assessment.rs
├── consensus_assessment.rs
├── scoring.rs
├── ranking.rs
├── tie_resolution.rs
├── disqualification.rs
├── justification.rs
└── evaluation_report.rs
```

Evaluation criteria shall be approved and versioned before applicable submission deadlines.

The system shall preserve the criteria used, original assessments, adjustments, evaluator identities and final justification.

A recommendation is not an award.

### 29\. Negotiations directory

```text
src/negotiations/
├── mod.rs
├── negotiation.rs
├── negotiation_round.rs
├── participant_reference.rs
├── proposal.rs
├── counterproposal.rs
├── concession.rs
├── revised_terms.rs
├── best_final_offer.rs
├── negotiation_record.rs
├── authority_check.rs
└── conclusion.rs
```

Negotiations must be permitted by the applicable procurement method and jurisdictional policy.

### 30\. Awards directory

```text
src/awards/
├── mod.rs
├── award.rs
├── award_line.rs
├── award_recommendation.rs
├── award_decision.rs
├── partial_award.rs
├── multiple_supplier_award.rs
├── conditional_award.rs
├── approval_reference.rs
├── notification_contract.rs
├── standstill_period.rs
├── challenge_reference.rs
├── award_amendment.rs
├── award_revocation.rs
└── conversion.rs
```

Award decisions shall not automatically recognise expenses, liabilities or financial assets.

### PART XIII — PROCUREMENT AGREEMENTS

### 31\. Agreements directory

```text
src/agreements/
├── mod.rs
├── agreement.rs
├── agreement_reference.rs
├── agreement_line.rs
├── agreement_version.rs
├── parties.rs
├── commercial_terms.rs
├── obligations.rs
├── milestones.rs
├── deliverables.rs
├── performance_requirements.rs
├── service_levels.rs
├── variation.rs
├── renewal.rs
├── extension.rs
├── termination.rs
├── expiry.rs
├── closure.rs
│
├── frameworks/
│   ├── mod.rs
│   ├── framework_agreement.rs
│   ├── supplier_panel.rs
│   ├── call_off.rs
│   ├── allocation_policy.rs
│   └── remaining_capacity.rs
│
├── blanket/
│   ├── mod.rs
│   ├── blanket_agreement.rs
│   ├── release_order.rs
│   └── consumption_tracking.rs
│
└── recurring/
    ├── mod.rs
    ├── recurring_agreement.rs
    ├── schedule.rs
    ├── renewal_review.rs
    └── order_generation_contract.rs
```

Procurement owns the operational lifecycle of procurement agreements.

The proposed Common Contracts foundation shall retain responsibility for shared contractual vocabulary and semantics.

The Documents platform shall retain authoritative contract documents.

### 32\. Supported agreement categories

| Category                    | Example                                     |
| --------------------------- | ------------------------------------------- |
| Goods supply                | Merchandise and raw materials               |
| Professional services       | Consulting and legal services               |
| Construction works          | Infrastructure construction                 |
| Equipment hire              | Machinery and vehicle rental                |
| Maintenance                 | Equipment servicing                         |
| Framework agreements        | Repeated purchases under agreed terms       |
| Recurring services          | Software and operational subscriptions      |
| Consignment                 | Supplier-held ownership arrangements        |
| Performance-based contracts | Deliverables linked to verified performance |
| Long-term supply            | Multi-period commercial supply arrangements |

### PART XIV — PURCHASE ORDERS

### 33\. Purchase orders directory

```text
src/purchase_orders/
├── mod.rs
├── purchase_order.rs
├── purchase_order_line.rs
├── purchase_order_revision.rs
├── creation.rs
├── numbering.rs
├── validation.rs
├── submission.rs
├── approval_reference.rs
├── issuance.rs
├── supplier_acknowledgement.rs
├── amendment.rs
├── change_order.rs
├── suspension.rs
├── cancellation.rs
├── closure.rs
├── reopening.rs
├── status.rs
│
├── schedules/
│   ├── mod.rs
│   ├── delivery_schedule.rs
│   ├── milestone_schedule.rs
│   ├── recurring_schedule.rs
│   └── schedule_revision.rs
│
└── allocations/
    ├── mod.rs
    ├── department_reference.rs
    ├── project_reference.rs
    ├── funding_reference.rs
    ├── cost_centre_reference.rs
    └── allocation_validation.rs
```

### 34\. Purchase order lifecycle

Draft

Pending approval

Approved

Issued

Acknowledged

Partially fulfilled

Fulfilled

Closed

Additional controlled states include rejected, suspended, disputed, cancelled and expired.

A purchase order must support multiple independent lines and delivery schedules.

One completed line must not incorrectly mark the entire order as fulfilled.

### PART XV — COMMITMENT MANAGEMENT

### 35\. Commitments directory

```text
src/commitments/
├── mod.rs
├── commitment_reference.rs
├── commitment_request.rs
├── reservation_request.rs
├── reservation_confirmation.rs
├── commitment_confirmation.rs
├── amendment_request.rs
├── release_request.rs
├── consumption_reference.rs
├── remaining_commitment_view.rs
├── funding_allocation.rs
├── multi_period_commitment.rs
├── conditional_commitment.rs
├── commitment_reconciliation.rs
└── recovery.rs
```

### 36\. Commitment versus financial recognition

| Event                   | Procurement consequence          | Financial consequence                            |
| ----------------------- | -------------------------------- | ------------------------------------------------ |
| Purchase requirement    | Demand recorded                  | Normally none                                    |
| Requisition approval    | Purchasing authority established | Depends on budget policy                         |
| Budget reservation      | Funding reserved                 | Budgetary control                                |
| Purchase order issuance | Commercial commitment            | Applicable commitment or encumbrance treatment   |
| Goods receipt           | Fulfilment evidence              | Recognition determined by Accounting             |
| Service acceptance      | Verified service performance     | Applicable expense or asset recognition          |
| Invoice verification    | Matched invoice evidence         | Payable recognition or reconciliation            |
| Settlement              | Settlement reference received    | Financial posting through authorised authorities |
| Cancellation            | Outstanding obligations reviewed | Applicable release or reversal                   |

A purchase order is not automatically an expense or a recognised liability.

Public-sector commitment accounting, encumbrance accounting and financial accounting shall remain distinguishable.

### 37\. Illustrative budget control

### Procurement budget illustration

Approved budget ($)

Actual expenditure ($)

Existing commitments ($)

New purchase request ($)

Currently available

### $4,000

After proposed commitment

### $2,500

Within illustrative available budget

Actual budget admission requires an authoritative, atomic reservation from Budgeting. A displayed available balance is not a reservation.

### PART XVI — PURCHASING EXECUTION

### 38\. Purchasing directory

```text
src/purchasing/
├── mod.rs
├── purchase_case.rs
├── purchase_request.rs
├── purchase_execution.rs
├── direct_purchase.rs
├── spot_purchase.rs
├── petty_purchase.rs
├── emergency_purchase.rs
├── catalogue_purchase.rs
├── framework_purchase.rs
├── recurring_purchase.rs
├── service_purchase.rs
├── works_purchase.rs
├── asset_purchase.rs
├── consignment_purchase.rs
├── purchase_confirmation.rs
└── reconciliation.rs
```

Simple purchasing shall be available without requiring artificial requisitions, tenders and contracts.

A simplified purchasing profile shall still preserve the relevant financial facts and applicable controls.

### PART XVII — SUPPLIER FULFILMENT

### 39\. Fulfilment directory

```text
src/fulfilment/
├── mod.rs
├── fulfilment.rs
├── fulfilment_line.rs
├── fulfilment_schedule.rs
├── supplier_confirmation.rs
├── advance_shipping_notice.rs
├── delivery_reference.rs
├── partial_fulfilment.rs
├── outstanding_quantity.rs
├── backorder.rs
├── substitution.rs
├── over_delivery.rs
├── under_delivery.rs
├── delay.rs
├── milestone_progress.rs
├── service_completion.rs
├── works_completion.rs
├── expediting.rs
└── completion.rs
```

Transport shall own actual transportation operations.

Procurement shall monitor whether the supplier satisfies the agreed delivery obligations.

### 40\. Fulfilment requirements

Procurement shall support:

* Partial deliveries and multiple delivery locations.

* Staggered delivery schedules.

* Goods in transit and drop shipments.

* Backorders and authorised substitutions.

* Service milestones and construction progress.

* Supplier delays and contractual exceptions.

* Delivery evidence and proof-of-performance references.

### PART XVIII — RECEIVING, INSPECTION AND ACCEPTANCE

### 41\. Receiving directory

```text
src/receiving/
├── mod.rs
├── receipt.rs
├── receipt_line.rs
├── goods_receipt_reference.rs
├── service_receipt.rs
├── works_receipt.rs
├── delivery_note_reference.rs
├── receiving_location.rs
├── received_quantity.rs
├── quantity_reconciliation.rs
├── damaged_delivery.rs
├── missing_delivery.rs
├── duplicate_receipt.rs
├── correction.rs
└── validation.rs
```

The authoritative physical inventory receipt shall remain with Inventory.

Procurement shall preserve the association between the purchase order, supplier delivery and confirmed inventory receipt.

### 42\. Inspection directory

```text
src/inspection/
├── mod.rs
├── inspection.rs
├── inspection_requirement.rs
├── inspection_plan.rs
├── specification_check.rs
├── quantity_check.rs
├── quality_check.rs
├── condition_check.rs
├── certificate_reference.rs
├── sample_reference.rs
├── nonconformance.rs
├── inspection_result.rs
└── reinspection.rs
```

### 43\. Acceptance directory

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
├── works_acceptance.rs
├── milestone_acceptance.rs
├── acceptance_evidence.rs
└── correction.rs
```

Receipt and acceptance must remain distinguishable.

Goods can physically arrive without satisfying contractual quality requirements.

### PART XIX — INVOICE MATCHING

### 44\. Matching directory

```text
src/matching/
├── mod.rs
├── match_request.rs
├── match_result.rs
├── match_policy.rs
├── match_reference.rs
├── match_revision.rs
├── matching_evidence.rs
│
├── strategies/
│   ├── mod.rs
│   ├── two_way.rs
│   ├── three_way.rs
│   ├── four_way.rs
│   ├── milestone_match.rs
│   ├── service_match.rs
│   ├── recurring_match.rs
│   └── extensible_strategy.rs
│
├── comparisons/
│   ├── mod.rs
│   ├── quantity.rs
│   ├── unit_price.rs
│   ├── currency.rs
│   ├── discounts.rs
│   ├── charges.rs
│   ├── tax_reference.rs
│   ├── delivery.rs
│   └── contractual_terms.rs
│
├── allocation/
│   ├── mod.rs
│   ├── invoice_line_allocation.rs
│   ├── receipt_allocation.rs
│   ├── order_line_allocation.rs
│   └── remaining_quantity.rs
│
└── exceptions/
    ├── mod.rs
    ├── price_variance.rs
    ├── quantity_variance.rs
    ├── missing_receipt.rs
    ├── missing_acceptance.rs
    ├── duplicate_invoice.rs
    ├── tolerance_exceeded.rs
    ├── exception_review.rs
    └── resolution.rs
```

### 45\. Matching strategies

### Two-way matching

Purchase order

Invoice

### Three-way matching

Purchase order

Receipt

Invoice

Verified matching result

### Four-way matching

Purchase order

Receipt

Inspection and acceptance

Invoice

Verified matching result

### 46\. Matching example

### Invoice quantity matching

2-way3-way4-way

Ordered units

Received units

Accepted units

Invoiced units

Eligible matched quantity

### 75

Unmatched quantity

### 25

Quantity exception requires resolution

This illustrates quantity matching only. Actual matching also checks previous allocations, prices, currencies, taxes, authorisation and applicable tolerances.

Matching shall not independently create a creditor balance or authorise settlement.

### PART XX — RETURNS, CANCELLATIONS, DISPUTES AND CLAIMS

### 47\. Returns directory

```text
src/returns/
├── mod.rs
├── return_request.rs
├── return_line.rs
├── return_authorisation.rs
├── return_reason.rs
├── supplier_confirmation.rs
├── inventory_return_reference.rs
├── replacement_request.rs
├── credit_note_reference.rs
├── refund_reference.rs
├── return_completion.rs
└── reconciliation.rs
```

### 48\. Cancellations directory

```text
src/cancellations/
├── mod.rs
├── cancellation_request.rs
├── cancellation_reason.rs
├── partial_cancellation.rs
├── cancellation_eligibility.rs
├── supplier_confirmation.rs
├── contractual_consequences.rs
├── commitment_release_reference.rs
├── financial_adjustment_reference.rs
└── completion.rs
```

### 49\. Disputes directory

```text
src/disputes/
├── mod.rs
├── dispute.rs
├── dispute_category.rs
├── disputed_quantity.rs
├── disputed_amount_reference.rs
├── disputed_terms.rs
├── supporting_evidence.rs
├── supplier_response.rs
├── escalation_reference.rs
├── settlement_agreement_reference.rs
├── resolution.rs
└── closure.rs
```

### 50\. Claims directory

```text
src/claims/
├── mod.rs
├── procurement_claim.rs
├── warranty_claim.rs
├── quality_claim.rs
├── shortage_claim.rs
├── delay_claim.rs
├── damage_claim.rs
├── contractual_penalty_reference.rs
├── compensation_reference.rs
├── claim_evidence.rs
└── resolution.rs
```

Financial consequences of claims, refunds, penalties and compensation shall be determined by the relevant financial domains.

### PART XXI — COMMERCIAL TERMS

### 51\. Commercial terms directory

```text
src/commercial_terms/
├── mod.rs
├── terms.rs
├── terms_version.rs
├── pricing_terms.rs
├── quantity_terms.rs
├── discount_terms.rs
├── delivery_terms.rs
├── settlement_terms.rs
├── warranty_terms.rs
├── retention_terms.rs
├── escalation_terms.rs
├── currency_terms.rs
├── tax_terms_reference.rs
├── insurance_terms_reference.rs
├── performance_security_reference.rs
├── title_transfer_reference.rs
├── risk_transfer_reference.rs
├── termination_terms.rs
└── validation.rs
```

Procurement shall preserve agreed commercial terms and their versions.

It shall not create independent financial mathematics, tax calculations, insurance valuations or legal contract interpretation engines.

### PART XXII — INTERNATIONAL PROCUREMENT

### 52\. International directory

```text
src/international/
├── mod.rs
├── international_purchase.rs
├── cross_border_supplier.rs
├── jurisdiction_reference.rs
├── origin_reference.rs
├── destination_reference.rs
├── currency_reference.rs
├── exchange_rate_reference.rs
├── trade_terms_reference.rs
├── customs_reference.rs
├── import_requirements.rs
├── export_requirements.rs
├── trade_restrictions_reference.rs
├── licence_reference.rs
├── origin_certificate_reference.rs
├── shipping_document_reference.rs
├── insurance_reference.rs
├── trade_finance_reference.rs
├── landed_cost_reference.rs
└── compliance_evidence.rs
```

### 53\. Worldwide purchasing support

| Requirement                    | Authoritative integration     |
| ------------------------------ | ----------------------------- |
| Multiple currencies            | Currency and Market Data      |
| Exchange-rate evidence         | Market Data                   |
| Customs duties                 | Taxation                      |
| International commercial terms | Contracts and Reference Data  |
| Country of origin              | Applicable reference datasets |
| Trade classifications          | Classification                |
| Import restrictions            | Compliance                    |
| Shipping                       | Transport                     |
| Cargo insurance                | Insurance                     |
| Letters of credit              | Finance                       |
| Landed cost                    | Costing                       |
| Foreign supplier identity      | Identity                      |
| Financial recognition          | Accounting                    |

International purchasing must not assume that every supplier, country or transaction uses the same currency, legal framework or commercial conventions.

### PART XXIII — PUBLIC PROCUREMENT

### 54\. Public procurement directory

```text
src/public_procurement/
├── mod.rs
├── public_procurement_case.rs
├── procuring_entity_reference.rs
├── procurement_plan_reference.rs
├── appropriation_reference.rs
├── statutory_method_reference.rs
├── threshold_policy_reference.rs
├── publication_requirements.rs
├── competition_requirements.rs
├── eligibility_requirements.rs
├── evaluation_committee.rs
├── conflict_declarations.rs
├── award_publication.rs
├── standstill_requirements.rs
├── challenge_reference.rs
├── emergency_procurement.rs
├── framework_procurement.rs
├── donor_funding_reference.rs
├── transparency_requirements.rs
├── disclosure_reference.rs
└── compliance_evidence.rs
```

Public procurement must support national, regional, municipal and international institutional requirements.

Procurement thresholds, tender deadlines, publication requirements, exemptions and review periods shall be effective-dated and jurisdiction-specific.

They must not be permanently hardcoded into the crate.

Supporting public procurement workflows does not automatically establish compliance with any particular country's legislation.

### PART XXIV — COLLABORATIVE AND SUSTAINABLE PROCUREMENT

### 55\. Collaborative directory

```text
src/collaborative/
├── mod.rs
├── collaborative_purchase.rs
├── participant_reference.rs
├── pooled_requirement.rs
├── group_purchase.rs
├── joint_sourcing.rs
├── shared_framework.rs
├── purchasing_authority.rs
├── allocation_agreement.rs
├── participant_commitment_reference.rs
├── fulfilment_allocation.rs
├── withdrawal.rs
└── reconciliation.rs
```

Collaborative purchasing shall support households, communities, cooperatives, business groups and institutional purchasing consortia.

Each participant's financial authority, Book ownership and privacy boundaries must remain independent.

### 56\. Sustainable procurement directory

```text
src/sustainable/
├── mod.rs
├── sustainability_requirements.rs
├── environmental_criteria.rs
├── social_criteria.rs
├── responsible_sourcing.rs
├── lifecycle_cost_reference.rs
├── emissions_reference.rs
├── circular_economy_criteria.rs
├── recycled_material_requirements.rs
├── supplier_declaration.rs
├── certification_reference.rs
└── assessment_reference.rs
```

Environmental accounting and emissions calculations shall remain with the Environmental domain.

Procurement shall use the verified results as purchasing criteria.

### PART XXV — SUPPLIER PERFORMANCE AND SUPPLY RISK

### 57\. Supplier performance directory

```text
src/supplier_performance/
├── mod.rs
├── performance_record.rs
├── performance_period.rs
├── delivery_performance.rs
├── quality_performance.rs
├── fulfilment_performance.rs
├── price_adherence.rs
├── contractual_adherence.rs
├── responsiveness.rs
├── dispute_history.rs
├── corrective_action.rs
├── performance_review.rs
├── scorecard.rs
└── performance_evidence.rs
```

### 58\. Procurement performance measures

| Measure                       | Purpose                            |
| ----------------------------- | ---------------------------------- |
| On-time delivery rate         | Delivery reliability               |
| Accepted quantity rate        | Quality and fulfilment performance |
| Order fulfilment rate         | Supplier completeness              |
| Average procurement lead time | Acquisition efficiency             |
| Purchase price variance       | Commercial price comparison        |
| Invoice match rate            | Procurement evidence quality       |
| Dispute frequency             | Supplier relationship performance  |
| Contract adherence            | Compliance with agreed terms       |
| Emergency purchase frequency  | Procurement planning effectiveness |
| Supplier concentration        | Dependency exposure                |

### 59\. Supply risk directory

```text
src/supply_risk/
├── mod.rs
├── exposure_reference.rs
├── supplier_dependency.rs
├── concentration_inputs.rs
├── critical_supply.rs
├── supply_disruption.rs
├── alternative_supplier.rs
├── lead_time_exposure.rs
├── geopolitical_risk_reference.rs
├── financial_risk_reference.rs
├── continuity_plan.rs
└── risk_assessment_reference.rs
```

The Risk domain shall remain the authoritative risk assessment engine.

Procurement shall provide supplier dependency and fulfilment evidence.

### PART XXVI — APPROVALS AND INTERNAL CONTROLS

### 60\. Approvals directory

```text
src/approvals/
├── mod.rs
├── approval_requirement.rs
├── approval_request.rs
├── approval_scope.rs
├── approval_reference.rs
├── approval_evidence.rs
├── approval_revision.rs
├── requisition_approval.rs
├── supplier_approval.rs
├── tender_approval.rs
├── award_approval.rs
├── order_approval.rs
├── amendment_approval.rs
├── exception_approval.rs
├── cancellation_approval.rs
└── invalidation.rs
```

### 61\. Controls directory

```text
src/controls/
├── mod.rs
├── control_policy.rs
├── control_result.rs
├── segregation_of_duties.rs
├── duplicate_purchase.rs
├── duplicate_invoice.rs
├── split_purchase_detection.rs
├── budget_control_reference.rs
├── supplier_eligibility.rs
├── related_party_check.rs
├── conflict_of_interest.rs
├── approval_integrity.rs
├── order_revision_control.rs
├── receipt_integrity.rs
├── matching_control.rs
├── exception_control.rs
├── emergency_control.rs
└── control_evidence.rs
```

### 62\. Segregation of duties

| Activity            | Applicable control               |
| ------------------- | -------------------------------- |
| Create requisition  | Authorised requester             |
| Approve requisition | Applicable approval authority    |
| Select suppliers    | Approved sourcing authority      |
| Evaluate bids       | Authorised evaluator             |
| Approve award       | Applicable independent authority |
| Issue order         | Authorised purchasing officer    |
| Receive goods       | Authorised receiving personnel   |
| Accept goods        | Applicable inspection authority  |
| Verify invoice      | Authorised matching personnel    |
| Recognise payable   | Financial authority              |
| Execute settlement  | Separate settlement authority    |

Small organisations and individual Books may have different approved control arrangements.

Procurement shall not impose enterprise staffing requirements on every individual user.

However, applicable legal requirements and security policies must never be bypassed.

### PART XXVII — LIFECYCLE AND EVIDENCE

### 63\. Lifecycle directory

```text
src/lifecycle/
├── mod.rs
├── procurement_case.rs
├── state.rs
├── transition.rs
├── transition_guard.rs
├── transition_evidence.rs
├── suspension.rs
├── resumption.rs
├── completion.rs
├── closure.rs
├── reopening.rs
└── reconciliation.rs
```

### 64\. Evidence directory

```text
src/evidence/
├── mod.rs
├── evidence_reference.rs
├── requirement_evidence.rs
├── supplier_evidence.rs
├── sourcing_evidence.rs
├── tender_evidence.rs
├── evaluation_evidence.rs
├── award_evidence.rs
├── agreement_evidence.rs
├── order_evidence.rs
├── receipt_evidence.rs
├── acceptance_evidence.rs
├── matching_evidence.rs
├── financial_reference.rs
├── approval_reference.rs
├── document_reference.rs
├── chronology.rs
└── verification.rs
```

Procurement shall maintain a traceable chain of operational evidence.

It shall not establish a competing financial ledger or independent general-purpose audit system.

### PART XXVIII — INTEGRATION WITH EXISTING AUTHORITIES

### 65\. Integration directory

```text
src/integration/
├── mod.rs
├── contracts.rs
├── authority_reference.rs
├── operation_context.rs
│
├── accounting/
│   ├── mod.rs
│   ├── purchase_fact.rs
│   ├── receipt_fact.rs
│   ├── service_acceptance_fact.rs
│   ├── return_fact.rs
│   └── recognition_outcome.rs
│
├── budgeting/
│   ├── mod.rs
│   ├── availability_request.rs
│   ├── reservation_request.rs
│   ├── commitment_request.rs
│   └── release_request.rs
│
├── inventory/
│   ├── mod.rs
│   ├── item_reference.rs
│   ├── replenishment_requirement.rs
│   ├── receipt_request.rs
│   └── receipt_confirmation.rs
│
├── payables/
│   ├── mod.rs
│   ├── supplier_reference.rs
│   ├── invoice_reference.rs
│   ├── matching_confirmation.rs
│   └── payable_reference.rs
│
├── costing/
│   ├── mod.rs
│   ├── estimated_cost_request.rs
│   ├── landed_cost_reference.rs
│   └── cost_result.rs
│
├── taxation/
│   ├── mod.rs
│   ├── tax_context.rs
│   └── tax_result_reference.rs
│
├── assets/
│   ├── mod.rs
│   ├── acquisition_fact.rs
│   └── asset_reference.rs
│
├── catalogue/
│   ├── mod.rs
│   ├── item_reference.rs
│   └── specification_reference.rs
│
├── workflow/
│   ├── mod.rs
│   ├── approval_request.rs
│   └── approval_outcome.rs
│
├── compliance/
│   ├── mod.rs
│   ├── assessment_request.rs
│   └── assessment_reference.rs
│
└── platform/
    ├── mod.rs
    ├── identity_reference.rs
    ├── security_evidence.rs
    ├── document_reference.rs
    ├── event_contract.rs
    ├── notification_contract.rs
    ├── capability_reference.rs
    └── reference_data_snapshot.rs
```

These modules define Procurement-owned integration contracts and evidence references.

They must not directly import sibling business-domain implementations.

Application orchestration shall compose the participating domains under the repository's dependency rules.

### 66\. End-to-end financial integration example

Consider an organisation purchasing 100 units of inventory at $10 each, excluding tax and additional charges.

Purchase order

### $1,000

Procurement records the approved commercial order.

Budget commitment

### $1,000

Budgeting establishes the applicable commitment.

Receive 60 units

### $600

Inventory confirms physical receipt.

Financial recognition

### $600

Accounting determines applicable recognition.

Remaining order

### $400

Procurement tracks outstanding commercial fulfilment.

Invoice and settlement

### $600

Payables and financial authorities process verified obligations.

For an accrual-accounting example where the inventory recognition criteria are met at receipt and the invoice has not yet arrived, Accounting might determine:

| Account                     | Debit | Credit |
| --------------------------- | ----- | ------ |
| Inventory                   | $600  |        |
| Goods received not invoiced |       | $600   |

When the applicable invoice is subsequently recognised:

| Account                     | Debit | Credit |
| --------------------------- | ----- | ------ |
| Goods received not invoiced | $600  |        |
| Trade payables              |       | $600   |

These are illustrative accounting treatments, not hardcoded Procurement posting instructions.

Accounting shall determine the actual treatment based on the Book's accounting framework, chart of accounts, contractual facts and applicable policies.

Ledger Core shall perform the authoritative posting.

### PART XXIX — CONTINUOUS FINANCIAL VISIBILITY

### 67\. Real-time financial processing

Vimbai shall not require users to wait for month-end or year-end closing before viewing procurement-related financial consequences.

When an authorised procurement event creates a financial recognition requirement, application orchestration shall submit the relevant facts immediately to the appropriate authorities.

| Information                      | Authoritative source     |
| -------------------------------- | ------------------------ |
| Outstanding requisitions         | Procurement              |
| Outstanding purchase orders      | Procurement              |
| Unfulfilled supplier obligations | Procurement              |
| Available budget                 | Budgeting                |
| Committed expenditure            | Budgeting                |
| Inventory received               | Inventory                |
| Goods received not invoiced      | Accounting               |
| Recognised supplier liabilities  | Payables and Accounting  |
| Financial statements             | Accounting and Reporting |
| Posted financial entries         | Ledger Core              |

The application must distinguish committed, pending, posted, rejected and indeterminate financial outcomes.

A pending financial operation must not be displayed as successfully posted.

### PART XXX — RECONCILIATION

### 68\. Reconciliation directory

```text
src/reconciliation/
├── mod.rs
├── reconciliation_case.rs
├── reconciliation_request.rs
├── requirement_to_order.rs
├── order_to_commitment.rs
├── order_to_receipt.rs
├── receipt_to_acceptance.rs
├── receipt_to_invoice.rs
├── invoice_to_payable.rs
├── return_to_adjustment.rs
├── order_closure.rs
├── discrepancy.rs
├── discrepancy_classification.rs
├── remediation_request.rs
└── reconciliation_result.rs
```

Procurement reconciliation shall compare operational facts and authoritative references.

It must not calculate a competing financial balance or silently modify financial history to eliminate a discrepancy.

### PART XXXI — PERSISTENCE, QUERIES AND PROJECTIONS

### 69\. Persistence directory

```text
src/persistence/
├── mod.rs
├── contracts.rs
├── requirement_repository.rs
├── requisition_repository.rs
├── supplier_relationship_repository.rs
├── sourcing_repository.rs
├── quotation_repository.rs
├── tender_repository.rs
├── evaluation_repository.rs
├── award_repository.rs
├── agreement_repository.rs
├── purchase_order_repository.rs
├── fulfilment_repository.rs
├── acceptance_repository.rs
├── matching_repository.rs
├── dispute_repository.rs
├── evidence_repository.rs
├── operation_repository.rs
└── transaction_contract.rs
```

Existing database adapters shall implement the required durable storage mechanisms.

Procurement shall not introduce independent SQLite or PostgreSQL engines.

### 70\. Queries directory

```text
src/queries/
├── mod.rs
├── query_context.rs
├── filters.rs
├── pagination.rs
├── sorting.rs
├── historical_query.rs
├── requisition_query.rs
├── supplier_query.rs
├── tender_query.rs
├── order_query.rs
├── fulfilment_query.rs
├── matching_query.rs
├── dispute_query.rs
└── evidence_query.rs
```

### 71\. Projections directory

```text
src/projections/
├── mod.rs
├── procurement_summary.rs
├── requisition_pipeline.rs
├── sourcing_pipeline.rs
├── tender_pipeline.rs
├── purchase_order_register.rs
├── outstanding_orders.rs
├── outstanding_deliveries.rs
├── supplier_performance_view.rs
├── matching_exception_view.rs
├── expenditure_reference_view.rs
├── commitment_reference_view.rs
├── procurement_cycle_view.rs
└── projection_reconciliation.rs
```

These are procurement-specific operational views.

General-purpose analytics and reporting remain with their respective authorities.

### PART XXXII — PROCUREMENT EVENTS

### 72\. Events directory

```text
src/events/
├── mod.rs
├── event_contract.rs
├── requirement_created.rs
├── requisition_submitted.rs
├── requisition_approved.rs
├── requisition_rejected.rs
├── supplier_qualified.rs
├── sourcing_started.rs
├── quotation_received.rs
├── tender_published.rs
├── bid_received.rs
├── evaluation_completed.rs
├── award_approved.rs
├── agreement_established.rs
├── order_issued.rs
├── order_amended.rs
├── order_acknowledged.rs
├── fulfilment_recorded.rs
├── receipt_confirmed.rs
├── acceptance_recorded.rs
├── matching_completed.rs
├── matching_exception.rs
├── return_authorised.rs
├── dispute_opened.rs
├── order_cancelled.rs
└── procurement_closed.rs
```

Event delivery, retries, subscriptions and transport shall remain with the existing Events platform.

Every event must identify its originating operation, scope, aggregate revision and applicable evidence references.

Duplicate event delivery must not produce duplicate purchase orders, budget commitments or financial postings.

### PART XXXIII — OFFLINE-FIRST PROCUREMENT

### 73\. Offline directory

```text
src/offline/
├── mod.rs
├── offline_profile.rs
├── offline_capabilities.rs
├── local_requirement.rs
├── local_requisition.rs
├── local_purchase_draft.rs
├── local_supplier_reference.rs
├── local_receipt_evidence.rs
├── authority_snapshot.rs
├── reference_data_snapshot.rs
├── deferred_approval.rs
├── deferred_commitment.rs
├── deferred_submission.rs
├── freshness_requirements.rs
└── reconnect_reconciliation.rs
```

### 74\. Offline operation matrix

| Operation                          | Offline behaviour                                            |
| ---------------------------------- | ------------------------------------------------------------ |
| Create purchasing requirement      | Supported locally                                            |
| Draft purchase requisition         | Supported locally                                            |
| Record supplier quotation          | Supported locally                                            |
| Capture receipt evidence           | Supported locally                                            |
| Record inspection evidence         | Supported locally                                            |
| Draft purchase order               | Supported locally                                            |
| Approve purchase order             | Only with valid applicable authority                         |
| Establish shared budget commitment | Requires authoritative reservation or preallocated authority |
| Issue legally binding order        | Requires applicable verified authority                       |
| Submit competitive bid             | Requires valid submission mechanism and deadline evidence    |
| Access sealed bids                 | Only through authorised opening controls                     |
| Post financial consequences        | Through the available authoritative financial engine         |
| Synchronise procurement records    | When authorised connectivity becomes available               |

Offline-first does not mean bypassing approvals, budget controls or supplier eligibility requirements.

An offline personal Book with an authoritative local engine may complete operations that a disconnected enterprise client cannot safely complete against a shared budget.

### PART XXXIV — SYNCHRONISATION AND FEDERATION

### 75\. Synchronisation directory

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
    ├── supplier_exchange.rs
    ├── purchase_order_exchange.rs
    ├── acknowledgement_exchange.rs
    ├── fulfilment_exchange.rs
    └── evidence_verification.rs
```

The existing Offline Sync platform shall implement replication and transfer.

Procurement shall define the business semantics for conflicting revisions and dependent operations.

### 76\. Federated procurement

Buyer organisation

Independent procurement records, budgets and Books

Supplier organisation

Independent sales, fulfilment and financial records

### Authorised document and evidence exchange

Purchase orders · Confirmations · Delivery evidence · Invoice references

Each organisation retains independent ownership and financial authority.

Neither participant shall gain automatic access to the other's internal ledger, budget or confidential supplier information.

### PART XXXV — CONCURRENCY

### 77\. Concurrency directory

```text
src/concurrency/
├── mod.rs
├── aggregate_revision.rs
├── optimistic_concurrency.rs
├── idempotency_contract.rs
├── concurrent_requisition.rs
├── concurrent_order_amendment.rs
├── concurrent_receipt.rs
├── concurrent_acceptance.rs
├── concurrent_matching.rs
├── commitment_coordination.rs
├── award_coordination.rs
├── duplicate_operation.rs
├── conflict_detection.rs
└── reconciliation.rs
```

### 78\. Critical concurrency scenarios

| Scenario                                          | Required guarantee                        |
| ------------------------------------------------- | ----------------------------------------- |
| Two users approve the same requisition            | One valid transition                      |
| Two departments reserve the same budget           | No unauthorised oversubscription          |
| Two officers amend the same order                 | Revision conflict detected                |
| Same delivery received twice                      | Duplicate receipt prevented               |
| Two invoices match the same receipt quantity      | No duplicate allocation                   |
| Supplier submits the same bid twice               | Idempotent submission semantics           |
| Award issued concurrently                         | Applicable award constraints preserved    |
| Cancellation races with delivery                  | Consistent outcome and reconciliation     |
| Offline amendment conflicts with online amendment | Explicit conflict resolution              |
| Financial acknowledgement is lost                 | Recover outcome without duplicate posting |

Actual isolation, locking and transaction guarantees shall be provided by existing database and runtime authorities.

Procurement shall define the business invariants those mechanisms must preserve.

### PART XXXVI — RESILIENCE AND RECOVERY

### 79\. Resilience directory

```text
src/resilience/
├── mod.rs
├── failure_classification.rs
├── dependency_failure.rs
├── supplier_unavailability.rs
├── interrupted_submission.rs
├── interrupted_approval.rs
├── interrupted_commitment.rs
├── interrupted_receipt.rs
├── interrupted_matching.rs
├── indeterminate_outcome.rs
├── degraded_operation.rs
├── retry_contract.rs
├── compensation_request.rs
└── failure_isolation.rs
```

### 80\. Recovery directory

```text
src/recovery/
├── mod.rs
├── recovery_plan.rs
├── operation_recovery.rs
├── pending_operation_recovery.rs
├── commitment_recovery.rs
├── order_recovery.rs
├── receipt_recovery.rs
├── matching_recovery.rs
├── financial_outcome_recovery.rs
├── projection_reconstruction.rs
├── evidence_reconstruction.rs
└── verification.rs
```

### 81\. Failure recovery requirements

| Failure                                | Required response                                 |
| -------------------------------------- | ------------------------------------------------- |
| Power loss during purchase creation    | Recover durable state                             |
| Network failure after order issuance   | Determine whether issuance succeeded              |
| Budgeting unavailable                  | Defer operations requiring budget authority       |
| Inventory unavailable                  | Preserve receipt evidence without inventing stock |
| Accounting unavailable                 | Preserve pending recognition requirement          |
| Duplicate event received               | Do not repeat completed operation                 |
| Supplier unavailable                   | Preserve existing obligations                     |
| One organisation's procurement failure | Isolate affected organisation                     |
| Storage exhausted                      | Stop unsafe writes                                |
| Invalid external document              | Reject or quarantine                              |
| Lost financial acknowledgement         | Resolve authoritative outcome                     |

Recovery shall never assume that an operation failed merely because its response was lost.

### PART XXXVII — SECURITY AND PRIVACY

### 82\. Security directory

```text
src/security/
├── mod.rs
├── threat_model.rs
├── operation_authority.rs
├── scope_validation.rs
├── approval_evidence.rs
├── supplier_identity_evidence.rs
├── supplier_change_control.rs
├── bid_confidentiality.rs
├── tender_integrity.rs
├── document_integrity.rs
├── commercial_term_integrity.rs
├── replay_protection.rs
├── fraud_indicator_reference.rs
├── security_decision_reference.rs
└── verification.rs
```

### 83\. Privacy directory

```text
src/privacy/
├── mod.rs
├── data_classification.rs
├── supplier_privacy.rs
├── commercial_confidentiality.rs
├── bid_confidentiality.rs
├── participant_visibility.rs
├── organisation_isolation.rs
├── disclosure_policy_reference.rs
├── sovereignty_constraints.rs
├── retention_reference.rs
└── diagnostics_redaction.rs
```

### 84\. Procurement threat model

| Threat                                    | Required protection                              |
| ----------------------------------------- | ------------------------------------------------ |
| Fictitious supplier                       | Authoritative identity verification              |
| Unauthorised supplier bank-detail changes | Independent verification and approval            |
| Duplicate purchasing                      | Duplicate-operation controls                     |
| Duplicate invoices                        | Cross-reference and matching controls            |
| Purchase splitting                        | Policy-driven detection and review               |
| Inflated prices                           | Commercial comparison and approved evaluation    |
| Unauthorised tender access                | Confidentiality and access enforcement           |
| Bid manipulation                          | Immutable revision and integrity evidence        |
| Collusion                                 | Conflict declarations and applicable risk review |
| False goods receipt                       | Verified receiving and acceptance evidence       |
| Unauthorised order amendment              | Revision-bound approval                          |
| Cross-Book leakage                        | Verified scope isolation                         |
| Forged approval                           | Authoritative approval evidence                  |
| Malicious documents                       | Existing secure document handling                |
| Unauthorised settlement                   | Independent financial authority                  |

Procurement-specific controls shall consume the existing Security and Access Control decisions.

They shall not replace those engines.

### PART XXXVIII — INTEROPERABILITY

### 85\. Interoperability directory

```text
src/interoperability/
├── mod.rs
├── import_contract.rs
├── export_contract.rs
├── external_identifier.rs
├── external_document_reference.rs
├── schema_mapping.rs
├── mapping_evidence.rs
├── compatibility.rs
│
├── electronic_procurement/
│   ├── mod.rs
│   ├── order_contract.rs
│   ├── order_response_contract.rs
│   ├── dispatch_advice_contract.rs
│   ├── receipt_advice_contract.rs
│   └── catalogue_exchange_contract.rs
│
├── standards/
│   ├── mod.rs
│   ├── ubl_reference.rs
│   ├── peppol_reference.rs
│   ├── edifact_reference.rs
│   ├── cxml_reference.rs
│   ├── ocds_reference.rs
│   └── gs1_reference.rs
│
└── legacy/
    ├── mod.rs
    ├── spreadsheet_mapping.rs
    ├── paper_document_reference.rs
    └── external_system_mapping.rs
```

### 86\. Candidate interoperability standards

| Standard                       | Potential application                          |
| ------------------------------ | ---------------------------------------------- |
| UBL                            | Electronic purchasing documents                |
| Peppol                         | Applicable business document exchange profiles |
| UN/EDIFACT                     | Electronic data interchange                    |
| cXML                           | Commercial procurement integration             |
| Open Contracting Data Standard | Public contracting transparency                |
| GS1                            | Product and logistics identifiers              |
| ISO 4217                       | Currency identification                        |
| ISO 3166                       | Country identification                         |
| ISO 8601                       | Date and time representation                   |
| UNSPSC                         | Products and services classification           |
| CPV                            | Applicable public procurement classification   |

The precise supported editions, profiles, licensing requirements and conformance obligations shall be verified before implementation.

Existing wire and integration adapters shall retain responsibility for transport and serialisation.

### PART XXXIX — MIGRATION

### 87\. Migration directory

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── legacy_purchase_reference.rs
├── legacy_supplier_reference.rs
├── legacy_order_reference.rs
├── legacy_receipt_reference.rs
├── historical_contract_reference.rs
├── spreadsheet_import_contract.rs
├── paper_import_contract.rs
├── duplicate_detection.rs
├── identifier_mapping.rs
├── opening_commitment_reference.rs
├── historical_preservation.rs
├── validation.rs
└── reconciliation.rs
```

### 88\. Migration from existing systems

Vimbai shall support migration of procurement records from paper books, spreadsheets, accounting applications, enterprise resource planning systems and legacy procurement platforms.

The existing Multimodal and OCR infrastructure may capture and extract document information.

Procurement shall validate the extracted commercial facts and preserve their evidence references.

Historical imports must not automatically recreate financial transactions already recorded in Ledger Core.

### PART XL — DIAGNOSTICS AND PERFORMANCE

### 89\. Diagnostics directory

```text
src/diagnostics/
├── mod.rs
├── procurement_health.rs
├── operation_trace.rs
├── approval_trace.rs
├── commitment_trace.rs
├── fulfilment_trace.rs
├── matching_trace.rs
├── reconciliation_trace.rs
├── dependency_health.rs
├── error_codes.rs
├── metrics_contract.rs
└── redaction.rs
```

### 90\. Performance directory

```text
src/performance/
├── mod.rs
├── batch_processing.rs
├── streaming_queries.rs
├── incremental_projections.rs
├── bounded_processing.rs
├── large_order_processing.rs
├── large_tender_processing.rs
├── supplier_search_contract.rs
├── cache_contract.rs
├── resource_budget.rs
└── performance_profile.rs
```

### 91\. Scalability requirements

Procurement shall support a single purchase on a low-powered mobile device and large purchasing programmes distributed across multiple organisations.

| Dimension            | Requirement                              |
| -------------------- | ---------------------------------------- |
| Suppliers            | No arbitrary business-count ceiling      |
| Purchase orders      | Scalable persistent retrieval            |
| Order lines          | Resource-aware processing                |
| Tender submissions   | Bounded streaming and validation         |
| Organisations        | Independent scope isolation              |
| Departments          | Extensible organisational references     |
| Currencies           | Shared currency infrastructure           |
| Jurisdictions        | Effective-dated reference data           |
| Concurrent users     | Verified isolation and conflict handling |
| Historical records   | Scalable indexing and retrieval          |
| Low-powered devices  | Selective data loading                   |
| Limited connectivity | Resumable and incremental exchange       |

Resource limits must remain enforceable and configurable. Scalability does not mean accepting unlimited resource consumption from untrusted requests.

### PART XLI — USER EXPERIENCE

### 92\. Procurement workspace

### Procurement

Illustrative enterprise workspace

Open purchase orders

### 48

Awaiting approval

### 7

Outstanding orders

### $24,500

Matching exceptions

### 3

### Purchasing activities

Requisitions

Purchasing requirements and approvals

Suppliers

Relationships and qualification

Sourcing and tenders

Quotations and supplier evaluation

Agreements

Commercial terms and obligations

Purchase orders

Orders and outstanding commitments

Receiving

Deliveries and acceptance

Invoice matching

Verification and exceptions

Performance

Procurement and supplier performance

Illustrative data and interface. Not an existing implemented screen.

### 93\. Adaptive user experience

| Personal or household | Enterprise or institutional      |
| --------------------- | -------------------------------- |
| Shopping requirements | Procurement plans                |
| Record purchase       | Purchase requisitions            |
| Compare prices        | Competitive sourcing             |
| Preferred shops       | Qualified supplier registers     |
| Purchase history      | Purchase order registers         |
| Household spending    | Budget commitment references     |
| Returns               | Formal return authorisations     |
| Receipts              | Receipt and acceptance workflows |

The Flutter application shall own presentation.

Procurement shall expose business contracts and authoritative operation outcomes.

### PART XLII — PUBLIC RUST INTERFACES

### 94\. Proposed `lib.rs`

```rust
#![forbid(unsafe_code)]

//! Universal procurement domain.
//!
//! Owns procurement requirements, sourcing,
//! supplier relationships, purchasing,
//! fulfilment obligations and matching evidence.
//!
//! Financial recognition and posting remain
//! with their existing authoritative components.

pub mod foundation;
pub mod context;
pub mod policies;
pub mod requirements;
pub mod planning;
pub mod requisitions;
pub mod suppliers;
pub mod qualification;
pub mod sourcing;
pub mod quotations;
pub mod tenders;
pub mod evaluation;
pub mod awards;
pub mod agreements;
pub mod purchase_orders;
pub mod fulfilment;
pub mod acceptance;
pub mod matching;
pub mod integration;
pub mod queries;
pub mod verification;

mod persistence;
mod concurrency;
mod recovery;
```

The final public surface shall expose only genuine consumer contracts.

### 95\. Procurement command contract

```rust
pub trait ProcurementCommandHandler {
    fn execute(
        &self,
        context: &ProcurementContext,
        command: ProcurementCommand,
    ) -> Result<ProcurementOutcome, ProcurementError>;
}
```

### 96\. Procurement repository contract

```rust
pub trait PurchaseOrderRepository {
    fn load(
        &self,
        scope: &BookScope,
        id: &PurchaseOrderId,
    ) -> Result<Option<PurchaseOrder>, ProcurementError>;

    fn save(
        &self,
        scope: &BookScope,
        order: &PurchaseOrder,
        expected_revision: Revision,
    ) -> Result<Revision, ProcurementError>;
}
```

### 97\. Financial recognition evidence contract

```rust
pub struct ProcurementRecognitionFact {
    pub operation_id: OperationId,
    pub purchase_order_id: PurchaseOrderId,
    pub receipt_reference: Option<ReceiptReference>,
    pub acceptance_reference: Option<AcceptanceReference>,
    pub supplier_reference: SupplierReference,
    pub commercial_amount: Money,
    pub currency_reference: CurrencyReference,
    pub effective_date: BusinessDate,
    pub evidence_references: Vec<EvidenceReference>,
}
```

These are illustrative proposed interfaces. Their types and signatures must be reconciled with existing Common, Store and application contracts before implementation.

### 98\. Proposed Cargo manifest

Following the existing Payables package convention:

```toml
[package]
name = "vimbai_service_procurement"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true

description = "Universal procurement and purchasing domain"

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

Additional dependencies shall be introduced only when justified by implemented responsibilities and repository governance.

No direct sibling-domain dependency shall be introduced.

### PART XLIII — SCHEMAS AND CONFIGURATION

### 99\. Schemas directory

```text
schemas/
├── README.md
├── requirements/
│   └── requirement.schema.json
├── requisitions/
│   ├── requisition.schema.json
│   └── requisition-line.schema.json
├── suppliers/
│   ├── relationship.schema.json
│   └── qualification.schema.json
├── sourcing/
│   └── sourcing-request.schema.json
├── quotations/
│   └── quotation.schema.json
├── tenders/
│   ├── tender.schema.json
│   └── bid.schema.json
├── evaluation/
│   └── evaluation.schema.json
├── awards/
│   └── award.schema.json
├── agreements/
│   └── agreement.schema.json
├── orders/
│   ├── purchase-order.schema.json
│   └── order-revision.schema.json
├── fulfilment/
│   └── fulfilment.schema.json
├── acceptance/
│   └── acceptance.schema.json
├── matching/
│   └── match-result.schema.json
└── evidence/
    └── procurement-evidence.schema.json
```

Public API schemas must reconcile with the repository's canonical `contracts/` infrastructure rather than establish another independently maintained API authority.

### 100\. Configuration directory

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
│   ├── procurement-methods.json
│   ├── approval-requirements.json
│   ├── supplier-qualification.json
│   ├── matching-strategies.json
│   └── exception-categories.json
├── lifecycle/
│   └── transition-policy.json
└── reference-data/
    └── required-datasets.json
```

Configuration shall be schema-validated, versioned and approved.

Jurisdiction-specific statutory data shall be consumed through the applicable reference-data and compliance authorities rather than copied into every procurement profile.

### PART XLIV — TESTING AND VERIFICATION

### 101\. Verification directory

```text
src/verification/
├── mod.rs
├── invariant_checks.rs
├── lifecycle_verification.rs
├── supplier_verification.rs
├── approval_verification.rs
├── commitment_verification.rs
├── tender_verification.rs
├── order_verification.rs
├── fulfilment_verification.rs
├── matching_verification.rs
├── reconciliation_verification.rs
├── evidence_verification.rs
└── conformance_report.rs
```

### 102\. Test directory

```text
tests/
├── unit/
│   ├── requisition.rs
│   ├── supplier_relationship.rs
│   ├── quotation.rs
│   ├── tender.rs
│   ├── evaluation.rs
│   ├── purchase_order.rs
│   ├── fulfilment.rs
│   └── matching.rs
├── integration/
│   ├── accounting.rs
│   ├── budgeting.rs
│   ├── inventory.rs
│   ├── payables.rs
│   ├── costing.rs
│   ├── taxation.rs
│   ├── assets.rs
│   ├── workflow.rs
│   └── database.rs
├── end_to_end/
│   ├── personal_purchase.rs
│   ├── household_purchase.rs
│   ├── commercial_purchase.rs
│   ├── inventory_purchase.rs
│   ├── service_purchase.rs
│   ├── asset_purchase.rs
│   ├── public_tender.rs
│   ├── international_purchase.rs
│   └── purchase_return.rs
├── concurrency/
│   ├── concurrent_orders.rs
│   ├── concurrent_amendments.rs
│   ├── concurrent_commitments.rs
│   ├── concurrent_receipts.rs
│   └── concurrent_matching.rs
├── security/
│   ├── cross_book_access.rs
│   ├── forged_approval.rs
│   ├── sealed_bid_access.rs
│   ├── duplicate_invoice.rs
│   └── unauthorised_amendment.rs
├── offline/
│   ├── local_purchase.rs
│   ├── deferred_commitment.rs
│   ├── offline_receipt.rs
│   └── reconnect_reconciliation.rs
├── resilience/
│   ├── interrupted_order.rs
│   ├── interrupted_commitment.rs
│   ├── lost_acknowledgement.rs
│   └── recovery.rs
├── property/
│   ├── quantity_invariants.rs
│   ├── lifecycle_invariants.rs
│   ├── allocation_invariants.rs
│   └── idempotency_invariants.rs
└── regression/
    ├── no_duplicate_financial_posting.rs
    ├── no_duplicate_receipt.rs
    ├── no_duplicate_matching.rs
    ├── rejected_approval_not_accepted.rs
    └── no_cross_book_leakage.rs
```

Cross-domain end-to-end tests requiring otherwise prohibited dependencies shall reside in the appropriate existing application or independent integration-test suites.

### 103\. Mandatory conformance scenarios

| Scenario                                       | Expected outcome                                  |
| ---------------------------------------------- | ------------------------------------------------- |
| Purchase without mandatory approval            | Rejected                                          |
| Requisition materially amended after approval  | Approval revalidation required                    |
| Purchase exceeds authorised budget             | Rejected or approved exception required           |
| Concurrent budget reservations                 | No unauthorised oversubscription                  |
| Supplier is suspended                          | Applicable new orders blocked                     |
| Tender submission is late                      | Applicable deadline policy enforced               |
| Sealed bid opened prematurely                  | Access denied                                     |
| Bid criteria changed improperly                | Invalid evaluation blocked                        |
| Duplicate purchase request                     | Existing outcome returned or conflict reported    |
| Partial delivery                               | Outstanding quantity preserved                    |
| Excess delivery                                | Explicit exception                                |
| Goods fail inspection                          | Acceptance withheld                               |
| Invoice exceeds accepted quantity              | Matching exception                                |
| Invoice already allocated                      | Duplicate allocation prevented                    |
| Purchase order cancelled after partial receipt | Existing fulfilment preserved                     |
| Return completed                               | Appropriate financial adjustment requested        |
| Accounting unavailable                         | Recognition remains pending                       |
| Lost posting acknowledgement                   | Existing authoritative outcome recovered          |
| Organisation attempts another Book's access    | Denied                                            |
| Device loses power                             | Durable state recovered                           |
| Dataset changes during evaluation              | Pinned applicable version preserved               |
| Historical procurement case retrieved          | Original evidence recoverable                     |
| New jurisdiction added                         | Existing engine remains extensible                |
| Supplier dispute raised                        | Applicable dispute workflow initiated             |
| Financial period remains open                  | Current authorised financial facts remain visible |

### PART XLV — BENCHMARKING

### 104\. Benchmark directory

```text
benches/
├── requisition_creation.rs
├── supplier_lookup.rs
├── quotation_comparison.rs
├── large_tender_evaluation.rs
├── purchase_order_creation.rs
├── large_purchase_order.rs
├── partial_fulfilment.rs
├── invoice_matching.rs
├── concurrent_operations.rs
├── historical_queries.rs
├── projection_reconstruction.rs
└── constrained_device.rs
```

Benchmarks shall measure throughput, latency, memory, storage, network consumption, concurrency behaviour and recovery time under verified deployment profiles.

No production throughput guarantee shall be claimed without measurements.

### PART XLVI — DOCUMENTATION ARCHITECTURE

### 105\. Documentation directory

```text
docs/
├── README.md
├── architecture/
│   ├── overview.md
│   ├── domain_boundaries.md
│   ├── authority_model.md
│   ├── dependency_model.md
│   └── lifecycle.md
├── procurement/
│   ├── requirements.md
│   ├── planning.md
│   ├── requisitions.md
│   ├── suppliers.md
│   ├── qualification.md
│   ├── sourcing.md
│   ├── quotations.md
│   ├── tendering.md
│   ├── evaluation.md
│   ├── awards.md
│   ├── agreements.md
│   └── purchase_orders.md
├── fulfilment/
│   ├── delivery.md
│   ├── receiving.md
│   ├── inspection.md
│   ├── acceptance.md
│   ├── matching.md
│   ├── returns.md
│   └── disputes.md
├── integration/
│   ├── accounting.md
│   ├── budgeting.md
│   ├── inventory.md
│   ├── catalogue.md
│   ├── payables.md
│   ├── costing.md
│   ├── taxation.md
│   ├── workflow.md
│   ├── reference_data.md
│   └── runtime.md
├── specialised/
│   ├── public_procurement.md
│   ├── international_procurement.md
│   ├── collaborative_procurement.md
│   └── sustainable_procurement.md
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

Every implemented file shall document its purpose, authority, inputs, outputs, invariants, dependencies, failure semantics, security considerations and verification requirements.

### PART XLVII — MANDATORY ARCHITECTURAL INVARIANTS

### 106\. Authority invariants

| ID      | Requirement                                              |
| ------- | -------------------------------------------------------- |
| PRC-001 | Ledger Core remains the sole financial posting authority |
| PRC-002 | Procurement never maintains a competing financial ledger |
| PRC-003 | Accounting owns financial recognition                    |
| PRC-004 | Payables owns creditor obligations                       |
| PRC-005 | Inventory owns physical stock movements                  |
| PRC-006 | Budgeting owns authoritative budget commitments          |
| PRC-007 | Catalogue owns product and service definitions           |
| PRC-008 | Costing owns authoritative cost calculations             |
| PRC-009 | Taxation owns statutory tax calculations                 |
| PRC-010 | Workflow owns general workflow execution                 |
| PRC-011 | Security owns security enforcement                       |
| PRC-012 | Identity owns authoritative identity                     |
| PRC-013 | Database adapters own persistence mechanisms             |
| PRC-014 | Runtime owns scheduling and execution infrastructure     |
| PRC-015 | Offline Sync owns replication                            |
| PRC-016 | Events owns event transport                              |
| PRC-017 | No prohibited domain-to-domain dependencies              |

### 107\. Business invariants

| ID      | Requirement                                                             |
| ------- | ----------------------------------------------------------------------- |
| PRC-018 | Every procurement operation has verified scope                          |
| PRC-019 | Every purchase order has stable identity                                |
| PRC-020 | Every material amendment has revision evidence                          |
| PRC-021 | Mandatory approvals cannot be bypassed                                  |
| PRC-022 | Approvals bind the applicable revision                                  |
| PRC-023 | Rejected requests cannot silently proceed                               |
| PRC-024 | Budget availability does not imply reservation                          |
| PRC-025 | Supplier eligibility is evaluated where required                        |
| PRC-026 | Tender confidentiality is preserved                                     |
| PRC-027 | Evaluation criteria remain historically reproducible                    |
| PRC-028 | Recommendations do not constitute awards                                |
| PRC-029 | Awards do not automatically constitute financial recognition            |
| PRC-030 | Purchase orders do not automatically constitute expenses                |
| PRC-031 | Receipt and acceptance remain distinguishable                           |
| PRC-032 | Partial fulfilment preserves outstanding obligations                    |
| PRC-033 | Duplicate receipts cannot increase accepted quantities                  |
| PRC-034 | Invoice allocations cannot consume the same eligible quantity twice     |
| PRC-035 | Matching exceptions remain explicit                                     |
| PRC-036 | Commercial commitments and financial liabilities remain distinguishable |
| PRC-037 | Cancellations preserve completed fulfilment evidence                    |
| PRC-038 | Corrections preserve historical traceability                            |
| PRC-039 | Disputed quantities remain identifiable                                 |
| PRC-040 | Monetary inputs use authoritative exact representations                 |

### 108\. Security and resilience invariants

| ID      | Requirement                                               |
| ------- | --------------------------------------------------------- |
| PRC-041 | Safe Rust implementation                                  |
| PRC-042 | Verified organisation and Book isolation                  |
| PRC-043 | Authoritative approval evidence                           |
| PRC-044 | No client-supplied identity assertions accepted as proof  |
| PRC-045 | Idempotent procurement commands                           |
| PRC-046 | Concurrent revisions cannot silently overwrite each other |
| PRC-047 | No duplicate financial consequences                       |
| PRC-048 | Indeterminate outcomes require reconciliation             |
| PRC-049 | Failed updates preserve valid prior state                 |
| PRC-050 | Offline operations respect applicable authority           |
| PRC-051 | Restricted supplier information remains confidential      |
| PRC-052 | Sealed bids remain protected                              |
| PRC-053 | Supplier failure does not corrupt unrelated operations    |
| PRC-054 | Organisation failure remains isolated                     |
| PRC-055 | Historical evidence remains recoverable                   |
| PRC-056 | Resource consumption is bounded                           |
| PRC-057 | No arbitrary permanent business capacity ceilings         |
| PRC-058 | No unverified financial posting success claims            |
| PRC-059 | No empty placeholder implementation counts as readiness   |
| PRC-060 | Production readiness requires independent verification    |

### PART XLVIII — IMPLEMENTATION ROADMAP

### 109\. Ordered implementation programme

| Stage | Required implementation                         |
| ----- | ----------------------------------------------- |
| 1     | Complete repository governance inspection       |
| 2     | Audit existing purchasing-related source code   |
| 3     | Reconcile Payables boundaries                   |
| 4     | Reconcile Accounting boundaries                 |
| 5     | Reconcile Inventory boundaries                  |
| 6     | Reconcile Catalogue boundaries                  |
| 7     | Reconcile Budgeting controls                    |
| 8     | Reconcile Workflow rejection behaviour          |
| 9     | Approve domain authority matrix                 |
| 10    | Establish workspace crate                       |
| 11    | Implement foundation contracts                  |
| 12    | Implement verified procurement context          |
| 13    | Implement policy resolution                     |
| 14    | Implement procurement profiles                  |
| 15    | Implement purchasing requirements               |
| 16    | Implement procurement planning                  |
| 17    | Implement requisitions                          |
| 18    | Implement supplier relationships                |
| 19    | Implement supplier qualification                |
| 20    | Implement sourcing                              |
| 21    | Implement quotations                            |
| 22    | Implement tendering                             |
| 23    | Implement sealed submission contracts           |
| 24    | Implement evaluation                            |
| 25    | Implement negotiation records                   |
| 26    | Implement awards                                |
| 27    | Implement procurement agreements                |
| 28    | Implement purchase orders                       |
| 29    | Integrate authoritative budget commitments      |
| 30    | Implement direct purchasing                     |
| 31    | Implement fulfilment                            |
| 32    | Integrate Inventory receiving                   |
| 33    | Implement inspection                            |
| 34    | Implement acceptance                            |
| 35    | Implement invoice matching                      |
| 36    | Implement returns                               |
| 37    | Implement cancellations                         |
| 38    | Implement disputes and claims                   |
| 39    | Implement commercial terms                      |
| 40    | Implement international procurement             |
| 41    | Implement public procurement                    |
| 42    | Implement collaborative procurement             |
| 43    | Implement sustainable procurement               |
| 44    | Implement supplier performance                  |
| 45    | Integrate Risk                                  |
| 46    | Integrate approval workflows                    |
| 47    | Implement procurement controls                  |
| 48    | Implement evidence preservation                 |
| 49    | Integrate Accounting                            |
| 50    | Integrate Payables                              |
| 51    | Integrate Costing and Taxation                  |
| 52    | Integrate Assets                                |
| 53    | Implement reconciliation                        |
| 54    | Integrate durable persistence                   |
| 55    | Implement operational queries                   |
| 56    | Implement procurement projections               |
| 57    | Integrate Events                                |
| 58    | Implement offline operation                     |
| 59    | Integrate synchronisation                       |
| 60    | Implement concurrency guarantees                |
| 61    | Implement recovery                              |
| 62    | Implement security contracts                    |
| 63    | Implement interoperability                      |
| 64    | Implement migration                             |
| 65    | Implement diagnostics                           |
| 66    | Execute independent conformance tests           |
| 67    | Execute concurrency and recovery tests          |
| 68    | Execute end-to-end financial verification       |
| 69    | Execute performance benchmarks                  |
| 70    | Complete documentation and readiness assessment |

### PART XLIX — D4 READINESS ASSESSMENT

### 110\. Proposed acceptance gates

Procurement design acceptance checklist

### 0 / 40

### 0%

Repository governance fully reconciled

Existing purchasing implementations audited

Procurement authority boundaries approved

Ledger Core independence established

Common monetary contracts reconciled

Catalogue integration specified

Inventory integration specified

Payables integration specified

Accounting integration specified

Budget commitment semantics specified

Workflow rejection semantics reconciled

Procurement profiles specified

Requirements and planning specified

Requisition lifecycle specified

Supplier qualification specified

Sourcing and quotations specified

Tender confidentiality specified

Evaluation and awards specified

Procurement agreements specified

Purchase order lifecycle specified

Commitment integration specified

Fulfilment semantics specified

Receiving and acceptance boundaries specified

Invoice matching specified

Returns and cancellations specified

International procurement specified

Public procurement specified

Approval controls specified

Evidence preservation specified

Persistence contracts specified

Offline authority specified

Concurrency invariants specified

Recovery semantics specified

Security threat model specified

Interoperability contracts specified

Migration requirements specified

End-to-end financial conformance specified

Performance verification specified

Independent design review completed

Formal D4 assessment completed

Reset checklist

This is a proposed design acceptance instrument, not an independently verified D4 rating.

### PART L — LONG-TERM IMPACT

### 111\. What Procurement adds to Vimbai

| Capability                       | Impact                                      |
| -------------------------------- | ------------------------------------------- |
| Purchase requisitions            | Controlled acquisition requests             |
| Supplier management              | Structured purchasing relationships         |
| Procurement planning             | Improved acquisition coordination           |
| Competitive sourcing             | Transparent commercial comparisons          |
| Tender management                | Institutional purchasing support            |
| Contract management              | Traceable commercial obligations            |
| Purchase orders                  | Authorised purchasing instructions          |
| Budget commitments               | Expenditure control before purchasing       |
| Receiving integration            | Operational and financial coordination      |
| Invoice matching                 | Reduced duplicate and incorrect obligations |
| Supplier performance             | Evidence-based supplier assessment          |
| International procurement        | Cross-border purchasing                     |
| Public procurement               | Government and institutional acquisition    |
| Collaborative procurement        | Community and collective purchasing         |
| Offline operation                | Purchasing in disconnected environments     |
| Continuous financial integration | Current financial visibility                |
| Historical evidence              | Reproducible procurement decisions          |

### 112\. Vimbai's complete commercial lifecycle

### Catalogue

Defines products and services

### Procurement

Acquires goods and services

### Inventory

Manages physical resources

### Payables

Supplier obligations

### Receivables

Customer obligations

### Costing

Resource costs

### Budgeting

Financial plans and controls

### Accounting

Financial recognition and measurement

### Ledger Core

One authoritative financial truth

### Reporting and Analytics

Continuous operational and financial visibility

### PART LI — REPOSITORY VERIFICATION STATUS

### 113\. Inspection completed

| Inspection                              | Status                           |
| --------------------------------------- | -------------------------------- |
| Repository access                       | Successful                       |
| Commit pinned                           | Verified                         |
| Complete domains inventory              | Verified — 325 entries           |
| Procurement directory absence           | Verified                         |
| Inventory design existence              | Verified                         |
| Catalogue design existence              | Verified                         |
| Payables manifest                       | Fully inspected                  |
| Purchases ledger implementation         | Opening source section inspected |
| Budget appropriation implementation     | Opening source section inspected |
| Accounting subsidiary journals          | Opening source section inspected |
| Workflow implementation                 | Opening source section inspected |
| Inventory design                        | Opening section inspected        |
| Catalogue design                        | Opening section inspected        |
| Payables design                         | Opening section inspected        |
| Complete sibling design reconciliation  | Pending                          |
| Complete purchasing consumer audit      | Pending                          |
| Current workspace manifest verification | Pending                          |
| Full governance and ADR inspection      | Pending                          |
| Compilation and testing                 | Not executed                     |
| Repository modifications                | None                             |
| Formal D4 assessment                    | Not established                  |

The proposed directory structure, procurement entities, lifecycle models, matching strategies and integration contracts are new architectural recommendations.

The repository inspection confirms relevant existing implementations and several important integration risks. It does not establish that every purchasing-related function throughout Vimbai has been audited.

The highest-priority blockers before implementation are the existing Budgeting commitment behaviour, Workflow rejection semantics, Payables reconciliation limitations and Accounting subsidiary journal treatment.

These must be corrected within their respective authoritative crates rather than worked around by duplicating their functionality in Procurement.

### PART LII — PERMANENT ARCHITECTURAL MANDATE

### 114\. Final specification

The `domains/procurement/` crate shall become Vimbai's universal procurement and purchasing authority.

It shall manage the entire acquisition lifecycle, from identifying a requirement through sourcing, supplier qualification, competitive tendering, contractual commitments, purchase orders, fulfilment, acceptance, invoice matching and procurement closure.

It shall support individuals, households, communities, sole traders, companies, cooperatives, governments and international organisations.

It shall operate across supported currencies, jurisdictions, industries, deployment environments and levels of connectivity.

Adding another industry, procurement method, jurisdiction or Book type shall ordinarily require extending the applicable policies, profiles and reference resources rather than rewriting the entire Procurement crate.

Procurement shall remain independently extensible, secure, concurrent, resilient, recoverable, historically reproducible and verifiable.

Procurement acquires. Catalogue defines. Inventory manages physical resources. Budgeting controls commitments. Payables manages obligations. Accounting determines financial recognition. Ledger Core preserves financial truth.

One universal procurement infrastructure. No duplication. No competing financial ledger. No arbitrary business capacity ceilings.


## Qualified calloff reservation against framework revision

### Ownership

This file owns reservation of Procurement agreement line capacity and release provenance.

### Does not own

This file does not own creating supplier liability or maintaining the authoritative budget balance.

### Invariants

The agreement owns award terms while a calloff consumes distinct quantity headroom only on an approved line revision. Reserve against a conditional expected revision; amendments create a new revision without silently resetting existing reservations. Repeated committed original operations return their reservation and leave headroom unchanged.

### Integration

~~~text
Approved framework line and scoped proposed calloff
   ↓
Qualified calloff reservation against framework revision
   ↓
Procurement release and Purchases acquisition planning
~~~

### Scalability

Page scoped reservations at a stable revision and independently qualify current headroom before accepting a calloff.

### Determinism

Use expected agreement revision, stable operation and exact unit; competing admissions converge on one committed winner where both cannot fit.

### Resource safety

Admit nothing when scope or capacity evidence is stale; treat a lost reply as unresolved until original reservation evidence is found.

### Errors

CalloffCapacityExceeded, ExpectedRevisionChanged, OriginalOutcomeUnknown.

### Serialization

Agreement, line, revision, Book scope, exact amount and unit, reservation and original operation references.

### Testing

**Proposed; NotRun.** Ceiling twelve units with racing calloffs of eight each: at most one commits, leaving four; retry recovers the original reservation, not a second claim or any payable.
