Worked for 52s

### VIMBAI — TRADE CRATE COMPREHENSIVE DESIGN DOCUMENT

Proposed location: `rust/crates/domains/trade/` Proposed package: `vimbai_service_trade` Primary design document: `TRADE-DESIGN.md` Architecture: Modular, offline-first, sovereign, distributed and independently verifiable Implementation language: Safe Rust Target readiness: D4 or higher Status: Proposed architecture, not implemented or production-certified

### PART I — Repository assessment and architectural foundations

### 1\. Repository inspection

I accessed the actual [Vimbai repository](https://github.com/Benwellonedge28/Vimbai?utm_source=chatgpt.com) through the Repository Manager.

The inspected repository snapshot is:

```text
7a45eb6d8064a24367e6a3a76132816a6d9b0ecc
```

The direct lookup of `rust/crates/domains/trade/` returned `directory_missing`.

Therefore, the Trade crate must be introduced as a new domain crate, while reconciling and reusing existing trade-related capabilities elsewhere in Vimbai.

The repository already contains the following relevant implementation files:

| Existing file                         | Relevant responsibility                |
| ------------------------------------- | -------------------------------------- |
| accounting/src/trading_account.rs     | Trading account accounting             |
| accounting/src/revenue_recognition.rs | Revenue recognition                    |
| accounting/src/document_currency.rs   | Document currency                      |
| accounting/src/exchange.rs            | Exchange-related accounting            |
| accounting/src/fx_balances.rs         | Foreign currency balances              |
| accounting/src/fx_revaluation.rs      | Foreign currency revaluation           |
| accounting/src/fx_settlement.rs       | Foreign currency settlement accounting |
| accounting/src/tax.rs                 | Tax accounting                         |
| accounting/src/taxes.rs               | Tax-related operations                 |
| accounting/src/intercompany.rs        | Intercompany accounting                |
| accounting/src/stock_adjustments.rs   | Stock adjustment accounting            |
| assets/src/inventory.rs               | Inventory-related asset functionality  |
| audit/src/compliance.rs               | Audit compliance                       |
| analytics/src/benchmarking.rs         | Benchmarking                           |

These are verified file locations. Their existence does not mean that every capability required for international and domestic trade is already implemented.

The new Trade crate must not recreate the trading account, inventory accounting, foreign exchange accounting or ledger.

### 2\. Purpose of the Trade crate

The Trade crate shall be Vimbai's authoritative domain for managing the commercial exchange of goods, services, commodities and other legally tradable economic resources between parties, markets and jurisdictions.

It shall support everything from a sole trader purchasing merchandise locally to multinational enterprises coordinating thousands of international trade transactions across multiple jurisdictions.

It shall manage the commercial lifecycle of trade, while delegating accounting, financial recognition, inventory ownership, transportation, taxation and other specialised responsibilities to their respective authoritative crates.

The fundamental distinction is:

Trade manages the commercial exchange. Accounting determines its financial treatment. Ledger Core records its authoritative financial consequences.

### 3\. Strategic objectives

The Trade crate shall be designed for:

* Domestic, regional and international trade.

* Wholesale, retail and business-to-business trade.

* Business-to-consumer and consumer-to-consumer trade.

* Import, export, re-export and transit trade.

* Goods, services, digital products and commodity trade.

* Formal and informal commercial environments.

* Single and multi-currency transactions.

* Multi-jurisdictional trade compliance.

* Commercial contracts and trade agreements.

* Trade documentation and evidence.

* Trade finance coordination.

* Customs and border clearance coordination.

* Trade dispute and claims management.

* Continuous commercial visibility.

* Offline operation and delayed synchronisation.

* High concurrency and distributed operation.

* Deterministic, independently verifiable processing.

* Extensible jurisdictional and industry-specific policies.

No country, currency, commodity, trade corridor, commercial model or organisation size shall be embedded as a permanent architectural restriction.

### 4\. Existing trade finance implementation

The repository contains an important existing implementation:

```text
rust/crates/domains/finance/src/trade_finance.rs
```

The inspected source uses:

* `vimbai_common::Money`

* `vimbai_store::BookScope`

* `vimbai_store::Graph`

* `vimbai_store::Records`

* `TRADE_INSTRUMENT`

It currently supports five trade finance instruments:

| Instrument             | Existing fee assumption |
| ---------------------- | ----------------------- |
| Letter of credit       | 0.2%                    |
| Documentary collection | 0.1%                    |
| Bank guarantee         | 1.5%                    |
| Advance payment        | 0%                      |
| Factoring              | 3%                      |

The inspected implementation also contains fixed monetary risk thresholds of 100,000 and 500,000, a fixed document requirement list and instrument lifecycle functionality.

These are existing implementation characteristics, not recommended universal commercial rules.

### 4.1 Required architectural treatment

The Trade crate shall not duplicate this implementation.

Instead:

* Finance shall remain responsible for trade finance instruments.

* Trade shall coordinate the commercial transactions supported by those instruments.

* Risk shall provide authoritative risk assessments.

* Treasury shall provide liquidity and foreign exchange exposure information.

* Banking shall coordinate bank relationships.

* Contracts shall manage contractual obligations.

* Compliance shall evaluate applicable regulatory requirements.

The existing fixed fees, instrument classifications and risk thresholds should be reconciled within their owning domains rather than copied into Trade.

### 5\. Existing neighbouring domains

The complete domain directory inventory also confirms the presence of the following relevant design directories:

```text
domains/catalogue/
domains/contracts/
domains/inventory/
domains/logistics/
domains/manufacturing/
domains/procurement/
domains/purchases/
domains/sales/
domains/transport/
domains/risk/
domains/insurance/
domains/public_finance/
```

Several currently contain design documents rather than implemented Rust crates.

The Trade design shall respect these intended boundaries without treating unimplemented capabilities as available production services.

### PART II — Domain ownership and boundaries

### 6\. Authoritative responsibilities

Trade shall own the following commercial concepts:

| Capability          | Trade responsibility                              |
| ------------------- | ------------------------------------------------- |
| Trade transaction   | Overall commercial exchange lifecycle             |
| Trade consignment   | Commercial grouping of traded goods               |
| Trade corridor      | Origin, destination and transit relationships     |
| Import              | Import commercial coordination                    |
| Export              | Export commercial coordination                    |
| Re-export           | Subsequent export coordination                    |
| Trade terms         | Application of agreed commercial terms            |
| Customs             | Declaration and clearance coordination            |
| Origin              | Trade-specific origin determination               |
| Tariff              | Applicability and preference coordination         |
| Trade documentation | Transaction-specific document requirements        |
| Trade agreements    | Application of agreement eligibility              |
| Trade finance       | Commercial instrument requirements and references |
| Trade settlement    | Commercial fulfilment and reconciliation status   |
| Trade disputes      | Commercial discrepancy and claim coordination     |
| Trade exposure      | Trade-specific exposure aggregation               |
| Trade intelligence  | Deterministic commercial insights                 |

### 7\. Responsibilities that must remain outside Trade

| Owning component | Responsibility not to duplicate                    |
| ---------------- | -------------------------------------------------- |
| Ledger Core      | Journals, postings, balances and ledger invariants |
| Ledger Services  | Ledger orchestration and verification              |
| Accounting       | Recognition, measurement and financial statements  |
| Sales            | Quotations, sales orders and sales fulfilment      |
| Purchases        | Purchase orders and purchase lifecycle             |
| Procurement      | Sourcing, tenders and supplier selection           |
| Inventory        | Stock quantities, reservations and movements       |
| Catalogue        | Product and service master data                    |
| Contracts        | Authoritative contractual obligations              |
| Logistics        | Shipment and supply-chain execution                |
| Transport        | Vehicles, journeys and carriage operations         |
| Costing          | Cost allocation and landed-cost calculation        |
| Taxation         | Authoritative tax and duty calculations            |
| Finance          | Trade finance instruments                          |
| Treasury         | Liquidity, FX exposure and treasury operations     |
| Insurance        | Insurance policies and claims adjudication         |
| Risk             | Risk models and authoritative assessments          |
| Identity         | Parties and verified identities                    |
| Security         | Access decisions and security enforcement          |
| Compliance       | Regulatory policy evaluation                       |
| Workflow         | Generic approval and workflow execution            |
| Reporting        | Report rendering and distribution                  |
| Runtime          | Execution, scheduling and resource management      |

### 8\. Architectural relationship

Conceptual coordination relationships. These are not direct sibling-crate dependency declarations. Cross-domain execution must pass through approved application contracts.

### PART III — Complete proposed directory architecture

### 9\. Root directory

```text
rust/crates/domains/trade/
├── Cargo.toml
├── README.md
├── TRADE-DESIGN.md
├── TRADE-CONTRACT.md
├── TRADE-INVARIANTS.md
├── TRADE-INTEGRATION.md
├── TRADE-SECURITY.md
├── TRADE-MIGRATION.md
├── TRADE-VERIFICATION.md
├── src/
├── config/
├── schemas/
├── reference_data/
├── fixtures/
├── tests/
├── benches/
├── examples/
├── verification/
├── evidence/
└── docs/
```

All directories below represent proposed target architecture. They shall be introduced progressively with working functionality, not populated with empty placeholders.

### 10\. Main source structure

```text
src/
├── lib.rs
├── foundation/
├── context/
├── policies/
├── profiles/
├── classifications/
├── transactions/
├── parties/
├── counterparties/
├── markets/
├── corridors/
├── domestic/
├── international/
├── wholesale/
├── retail/
├── bilateral/
├── multilateral/
├── barter/
├── consignment/
├── agency/
├── distribution/
├── merchanting/
├── imports/
├── exports/
├── reexports/
├── transit/
├── goods/
├── services/
├── digital_trade/
├── commodities/
├── agricultural_trade/
├── industrial_trade/
├── energy_trade/
├── commercial_terms/
├── agreements/
├── commercial_commitments/
├── pricing_coordination/
├── order_coordination/
├── fulfilment/
├── trade_documents/
├── documentary_requirements/
├── customs/
├── tariffs/
├── origin/
├── preferential_trade/
├── trade_measures/
├── trade_restrictions/
├── licensing/
├── permits/
├── border_clearance/
├── bonded_trade/
├── free_trade_zones/
├── trade_facilitation/
├── shipment_coordination/
├── delivery_coordination/
├── inspection/
├── quality/
├── acceptance/
├── landed_cost/
├── taxation_coordination/
├── currency_coordination/
├── trade_finance/
├── documentary_credit/
├── documentary_collection/
├── guarantees/
├── receivables_finance/
├── insurance_coordination/
├── settlement_coordination/
├── trade_credit/
├── exposure/
├── trade_risk/
├── trade_compliance/
├── sustainability/
├── traceability/
├── trade_statistics/
├── trade_economics/
├── returns/
├── claims/
├── disputes/
├── cancellation/
├── lifecycle/
├── accounting_integration/
├── financial_references/
├── reconciliation/
├── controls/
├── approvals/
├── evidence/
├── intelligence/
├── queries/
├── projections/
├── metrics/
├── events/
├── persistence/
├── integration/
├── interoperability/
├── offline/
├── synchronisation/
├── concurrency/
├── distributed/
├── federation/
├── resilience/
├── recovery/
├── security/
├── privacy/
├── compatibility/
├── migration/
├── performance_engineering/
└── verification/
```

### PART IV — Foundations and commercial models

### 11\. Foundation

```text
foundation/
├── mod.rs
├── identifiers.rs
├── errors.rs
├── result.rs
├── version.rs
├── capabilities.rs
├── invariants.rs
├── validation.rs
├── references.rs
├── temporal.rs
├── provenance.rs
├── quantities.rs
└── monetary_references.rs
```

Foundation shall define Trade-specific identifiers, validated domain types and references to shared monetary, currency, quantity and temporal types.

It must not create a second implementation of Money, currency, units or general-purpose mathematics.

### 12\. Context

```text
context/
├── mod.rs
├── book.rs
├── organisation.rs
├── jurisdiction.rs
├── commercial.rs
├── transaction.rs
├── authority.rs
├── effective_time.rs
└── execution.rs
```

Every trade operation must carry sufficient context to establish its Book, organisation, authority, applicable jurisdiction, effective date and execution conditions.

### 13\. Policies

```text
policies/
├── mod.rs
├── registry.rs
├── versioning.rs
├── resolution.rs
├── precedence.rs
├── effective_dates.rs
├── validation.rs
├── commercial/
│   ├── mod.rs
│   ├── eligibility.rs
│   ├── transaction_limits.rs
│   ├── counterparty.rs
│   └── terms.rs
├── jurisdictional/
│   ├── mod.rs
│   ├── import.rs
│   ├── export.rs
│   ├── transit.rs
│   └── restrictions.rs
└── operational/
    ├── mod.rs
    ├── documentation.rs
    ├── approval.rs
    ├── offline.rs
    └── exceptions.rs
```

Trade policies shall be versioned, effective-dated, attributable to an authority and reproducible.

Business limits must not be hardcoded into Rust source. Operational resource limits must be configurable and enforced through the appropriate runtime mechanisms.

### 14\. Trade profiles

```text
profiles/
├── mod.rs
├── registry.rs
├── individual.rs
├── household.rs
├── community.rs
├── sole_trader.rs
├── company.rs
├── cooperative.rs
├── multinational.rs
├── public_institution.rs
├── nonprofit.rs
└── custom.rs
```

Profiles shall determine applicable capabilities and commercial workflows without creating separate implementations of Trade for each Book type.

A new Book type shall be accommodated through profile and integration extensions.

### 15\. Classifications

```text
classifications/
├── mod.rs
├── trade_type.rs
├── transaction_type.rs
├── commercial_channel.rs
├── movement_type.rs
├── goods_category.rs
├── service_category.rs
├── customs_procedure.rs
├── market_segment.rs
└── mappings.rs
```

Trade-specific classifications shall reference common classification registries rather than maintain conflicting universal classifications.

### PART V — Trade transactions

### 16\. Transaction aggregate

```text
transactions/
├── mod.rs
├── aggregate.rs
├── identity.rs
├── registry.rs
├── header.rs
├── lines.rs
├── participants.rs
├── commercial_value.rs
├── quantities.rs
├── conditions.rs
├── milestones.rs
├── obligations.rs
├── amendments.rs
├── versions.rs
├── status.rs
├── commands/
│   ├── mod.rs
│   ├── create.rs
│   ├── amend.rs
│   ├── confirm.rs
│   ├── suspend.rs
│   ├── resume.rs
│   └── terminate.rs
└── validation/
    ├── mod.rs
    ├── completeness.rs
    ├── consistency.rs
    ├── eligibility.rs
    └── references.rs
```

A trade transaction shall support multiple parties, goods, services, orders, consignments, shipments, currencies, jurisdictions and financial references.

A trade transaction is not a journal entry, invoice, purchase order or shipment.

It is the commercial aggregate connecting those independently authoritative records.

### 17\. Trade transaction data model

```rust
pub struct TradeTransaction {
    pub id: TradeId,
    pub book: BookReference,
    pub organisation: OrganisationReference,
    pub revision: TradeRevision,
    pub classification: TradeClassification,
    pub participants: Vec<TradeParticipant>,
    pub lines: Vec<TradeLine>,
    pub commercial_terms: CommercialTermsReference,
    pub jurisdiction_context: JurisdictionContext,
    pub commitments: Vec<CommitmentReference>,
    pub status: TradeStatus,
    pub evidence: Vec<EvidenceReference>,
    pub policy_version: PolicyVersion,
}
```

This is an illustrative target contract, not a claim that these exact Rust types already exist.

Production types must be reconciled with the existing workspace.

### 18\. Trade participants

```text
parties/
├── mod.rs
├── participant.rs
├── roles.rs
├── relationships.rs
├── buyer.rs
├── seller.rs
├── importer.rs
├── exporter.rs
├── consignee.rs
├── consignor.rs
├── intermediary.rs
├── agent.rs
├── broker.rs
├── customs_representative.rs
└── authority_references.rs

counterparties/
├── mod.rs
├── eligibility.rs
├── relationship_status.rs
├── commercial_history.rs
├── restrictions.rs
├── due_diligence_references.rs
└── risk_references.rs
```

Identity verification and legal identity records remain authoritative in Identity and associated services.

### PART VI — Markets and trade models

### 19\. Markets and corridors

```text
markets/
├── mod.rs
├── registry.rs
├── domestic.rs
├── regional.rs
├── international.rs
├── market_access.rs
├── market_conditions.rs
├── market_data_references.rs
└── eligibility.rs

corridors/
├── mod.rs
├── registry.rs
├── origin.rs
├── destination.rs
├── transit_points.rs
├── border_points.rs
├── restrictions.rs
├── alternatives.rs
└── disruption.rs
```

Corridors describe commercial and jurisdictional trade relationships. Physical route planning belongs to Logistics and Transport.

### 20\. Domestic and international trade

```text
domestic/
├── mod.rs
├── local_trade.rs
├── interregional.rs
├── domestic_requirements.rs
└── lifecycle.rs

international/
├── mod.rs
├── cross_border.rs
├── jurisdiction_resolution.rs
├── market_access.rs
├── foreign_trade_requirements.rs
├── multi_jurisdiction.rs
└── lifecycle.rs
```

Domestic trade must not be forced through irrelevant international customs workflows.

### 21\. Wholesale and retail

```text
wholesale/
├── mod.rs
├── bulk_trade.rs
├── commercial_conditions.rs
├── distributor_relationships.rs
├── quantity_commitments.rs
└── fulfilment_coordination.rs

retail/
├── mod.rs
├── commercial_exchange.rs
├── channel_references.rs
├── consumer_requirements.rs
├── returns_coordination.rs
└── transaction_references.rs
```

These modules shall coordinate commercial characteristics without implementing independent sales engines.

### 22\. Alternative trade arrangements

```text
bilateral/
├── mod.rs
├── arrangements.rs
├── obligations.rs
└── reconciliation.rs

multilateral/
├── mod.rs
├── participants.rs
├── obligation_network.rs
├── dependencies.rs
└── reconciliation.rs

barter/
├── mod.rs
├── exchange_agreement.rs
├── reciprocal_obligations.rs
├── valuation_references.rs
├── partial_exchange.rs
└── completion.rs

consignment/
├── mod.rs
├── arrangement.rs
├── ownership_references.rs
├── custody_references.rs
├── sale_confirmation.rs
├── unsold_returns.rs
└── reconciliation.rs

agency/
├── mod.rs
├── principal.rs
├── agent.rs
├── authority.rs
├── commission_references.rs
└── obligations.rs

distribution/
├── mod.rs
├── arrangements.rs
├── territories.rs
├── exclusivity.rs
├── channel_obligations.rs
└── performance.rs

merchanting/
├── mod.rs
├── acquisition.rs
├── onward_sale.rs
├── offshore_delivery.rs
├── jurisdiction_context.rs
└── reconciliation.rs
```

The architecture shall distinguish principal and agent arrangements, custody and ownership, and physical possession and financial recognition.

### PART VII — Import, export and transit

### 23\. Imports

```text
imports/
├── mod.rs
├── aggregate.rs
├── registration.rs
├── importer_requirements.rs
├── eligibility.rs
├── pre_import/
│   ├── mod.rs
│   ├── permits.rs
│   ├── licences.rs
│   ├── restrictions.rs
│   └── documentation.rs
├── arrival/
│   ├── mod.rs
│   ├── arrival_notice.rs
│   ├── consignment.rs
│   └── discrepancy.rs
├── clearance/
│   ├── mod.rs
│   ├── declaration.rs
│   ├── assessment.rs
│   ├── inspection.rs
│   └── release.rs
└── completion/
    ├── mod.rs
    ├── receipt.rs
    ├── evidence.rs
    └── reconciliation.rs
```

### 24\. Exports

```text
exports/
├── mod.rs
├── aggregate.rs
├── registration.rs
├── exporter_requirements.rs
├── eligibility.rs
├── pre_export/
│   ├── mod.rs
│   ├── authorisation.rs
│   ├── origin_evidence.rs
│   ├── inspection.rs
│   └── documentation.rs
├── dispatch/
│   ├── mod.rs
│   ├── declaration.rs
│   ├── release.rs
│   └── departure_evidence.rs
└── completion/
    ├── mod.rs
    ├── delivery_evidence.rs
    ├── proceeds_references.rs
    └── reconciliation.rs
```

### 25\. Re-exports

```text
reexports/
├── mod.rs
├── original_import.rs
├── eligibility.rs
├── processing_history.rs
├── origin_reassessment.rs
├── drawback_references.rs
├── declaration.rs
└── completion.rs
```

### 26\. Transit trade

```text
transit/
├── mod.rs
├── arrangement.rs
├── transit_jurisdictions.rs
├── guarantees.rs
├── transit_documents.rs
├── border_events.rs
├── discharge.rs
└── exceptions.rs
```

A consignment crossing a transit jurisdiction must not automatically be treated as an import for domestic consumption.

### PART VIII — Goods, services and industry trade

### 27\. Goods

```text
goods/
├── mod.rs
├── trade_line.rs
├── catalogue_reference.rs
├── classification_reference.rs
├── quantity_reference.rs
├── packaging.rs
├── condition.rs
├── origin_reference.rs
├── batch_reference.rs
├── serial_reference.rs
└── restrictions.rs
```

### 28\. Services

```text
services/
├── mod.rs
├── service_trade.rs
├── delivery_mode.rs
├── place_of_supply.rs
├── cross_border_services.rs
├── professional_services.rs
├── remote_services.rs
├── service_milestones.rs
├── acceptance_evidence.rs
└── regulatory_requirements.rs
```

The service trade model shall accommodate the four commonly recognised modes of international service supply: cross-border supply, consumption abroad, commercial presence and presence of natural persons.

### 29\. Digital trade

```text
digital_trade/
├── mod.rs
├── digital_goods.rs
├── digital_services.rs
├── electronic_delivery.rs
├── licence_references.rs
├── subscription_references.rs
├── digital_acceptance.rs
├── jurisdiction_evidence.rs
└── compliance_requirements.rs
```

### 30\. Commodity trade

```text
commodities/
├── mod.rs
├── commodity_reference.rs
├── grades.rs
├── quality_specification.rs
├── quantity_commitments.rs
├── delivery_windows.rs
├── price_reference.rs
├── physical_delivery.rs
├── inspection.rs
├── shortages.rs
└── reconciliation.rs
```

Common Commodities shall remain responsible for shared commodity definitions.

Investment and Finance shall remain responsible for financial derivatives and instruments. Trade may coordinate physical delivery obligations associated with those instruments.

### 31\. Agricultural trade

```text
agricultural_trade/
├── mod.rs
├── produce.rs
├── harvest_references.rs
├── grading.rs
├── seasonal_contracts.rs
├── sanitary_requirements.rs
├── phytosanitary_requirements.rs
├── perishability.rs
├── cold_chain_references.rs
└── traceability.rs
```

### 32\. Industrial and energy trade

```text
industrial_trade/
├── mod.rs
├── raw_materials.rs
├── components.rs
├── machinery.rs
├── technical_requirements.rs
├── conformity_evidence.rs
└── industrial_obligations.rs

energy_trade/
├── mod.rs
├── fuel.rs
├── electricity.rs
├── gas.rs
├── delivery_commitments.rs
├── metering_references.rs
├── quality_requirements.rs
└── reconciliation.rs
```

Additional industries shall be introduced through extensible profiles rather than rewriting the transaction engine.

### PART IX — Commercial terms and agreements

### 33\. Commercial terms

```text
commercial_terms/
├── mod.rs
├── registry.rs
├── versioning.rs
├── resolution.rs
├── custom_terms.rs
├── named_place.rs
├── obligations.rs
├── cost_responsibility.rs
├── risk_transfer.rs
├── delivery_conditions.rs
└── incoterms/
    ├── mod.rs
    ├── registry.rs
    ├── editions.rs
    ├── exw.rs
    ├── fca.rs
    ├── cpt.rs
    ├── cip.rs
    ├── dap.rs
    ├── dpu.rs
    ├── ddp.rs
    ├── fas.rs
    ├── fob.rs
    ├── cfr.rs
    └── cif.rs
```

The architecture shall accommodate Incoterms editions and custom contractual terms.

| Term | General commercial characteristic   |
| ---- | ----------------------------------- |
| EXW  | Goods made available at named place |
| FCA  | Delivery to carrier                 |
| CPT  | Carriage paid to named destination  |
| CIP  | Carriage and insurance paid         |
| DAP  | Delivered at named place            |
| DPU  | Delivered at place unloaded         |
| DDP  | Delivered duty paid                 |
| FAS  | Free alongside ship                 |
| FOB  | Free on board                       |
| CFR  | Cost and freight                    |
| CIF  | Cost, insurance and freight         |

The selected term, edition, named place and agreed variations must be recorded.

Risk transfer, legal ownership transfer, physical delivery and accounting recognition shall remain separate concepts. Incoterms alone do not determine all four.

### 34\. Trade agreements

```text
agreements/
├── mod.rs
├── agreement_reference.rs
├── applicability.rs
├── parties.rs
├── jurisdiction_membership.rs
├── effective_dates.rs
├── conditions.rs
├── preferential_access.rs
├── exceptions.rs
├── suspension.rs
└── evidence.rs
```

Trade shall accommodate arrangements such as AfCFTA, COMESA, SADC, bilateral agreements, customs unions and other regional or international trade frameworks.

No agreement shall be assumed applicable merely because two countries participate in it. Product eligibility, origin rules, effective dates and exceptions must also be evaluated.

### 35\. Commercial commitments

```text
commercial_commitments/
├── mod.rs
├── commitment.rs
├── quantities.rs
├── delivery.rs
├── documentation.rs
├── acceptance.rs
├── financial_conditions.rs
├── conditional_obligations.rs
├── dependencies.rs
├── fulfilment.rs
└── breach.rs
```

Contracts shall remain authoritative for contractual obligations. Trade shall track their application and commercial fulfilment.

### PART X — Pricing, orders and fulfilment

### 36\. Pricing coordination

```text
pricing_coordination/
├── mod.rs
├── agreed_price.rs
├── price_basis.rs
├── quotation_reference.rs
├── negotiated_conditions.rs
├── volume_conditions.rs
├── discount_references.rs
├── commodity_index_reference.rs
├── price_adjustment.rs
├── provisional_price.rs
├── final_price.rs
└── reconciliation.rs
```

The Trade crate shall record agreed commercial prices and pricing conditions, not duplicate Catalogue pricing or Costing algorithms.

### 37\. Order coordination

```text
order_coordination/
├── mod.rs
├── sales_order_reference.rs
├── purchase_order_reference.rs
├── order_matching.rs
├── line_matching.rs
├── partial_orders.rs
├── consolidated_orders.rs
├── amendments.rs
├── discrepancies.rs
└── completion.rs
```

### 38\. Fulfilment

```text
fulfilment/
├── mod.rs
├── aggregate.rs
├── plan.rs
├── milestones.rs
├── partial_fulfilment.rs
├── multiple_shipments.rs
├── multiple_deliveries.rs
├── outstanding_obligations.rs
├── over_delivery.rs
├── under_delivery.rs
├── exceptions.rs
└── completion.rs
```

A single trade transaction must support many orders, shipments, invoices and deliveries without double-counting commercial value.

### PART XI — Trade documentation

### 39\. Trade document coordination

```text
trade_documents/
├── mod.rs
├── registry.rs
├── document_reference.rs
├── versions.rs
├── provenance.rs
├── authenticity.rs
├── amendments.rs
├── presentation.rs
├── commercial/
│   ├── mod.rs
│   ├── commercial_invoice.rs
│   ├── proforma_invoice.rs
│   ├── packing_list.rs
│   └── purchase_order.rs
├── transport/
│   ├── mod.rs
│   ├── bill_of_lading.rs
│   ├── air_waybill.rs
│   ├── road_consignment.rs
│   ├── rail_consignment.rs
│   └── multimodal_document.rs
├── regulatory/
│   ├── mod.rs
│   ├── certificate_of_origin.rs
│   ├── customs_declaration.rs
│   ├── import_licence.rs
│   ├── export_licence.rs
│   ├── conformity_certificate.rs
│   └── inspection_certificate.rs
├── financial/
│   ├── mod.rs
│   ├── letter_of_credit.rs
│   ├── guarantee.rs
│   ├── insurance_certificate.rs
│   └── collection_instruction.rs
└── electronic/
    ├── mod.rs
    ├── electronic_records.rs
    ├── transferable_records.rs
    ├── integrity_evidence.rs
    └── control_evidence.rs
```

Document content shall remain in the appropriate document and storage infrastructure.

Trade shall own document applicability, commercial relationships, presentation status and validation outcomes.

### 40\. Documentary requirements

```text
documentary_requirements/
├── mod.rs
├── requirement.rs
├── resolution.rs
├── conditional_requirements.rs
├── jurisdiction_requirements.rs
├── instrument_requirements.rs
├── commodity_requirements.rs
├── transport_requirements.rs
├── completeness.rs
├── discrepancy.rs
├── expiry.rs
└── waiver.rs
```

Document requirements must be dynamically resolved. A universal fixed list of four documents is insufficient for all trade transactions.

Multimodal and OCR capabilities may extract document information, but extracted information shall not automatically become authoritative without validation.

### PART XII — Customs and border management

### 41\. Customs

```text
customs/
├── mod.rs
├── context.rs
├── authorities.rs
├── procedures/
│   ├── mod.rs
│   ├── home_consumption.rs
│   ├── temporary_admission.rs
│   ├── inward_processing.rs
│   ├── outward_processing.rs
│   ├── warehousing.rs
│   └── transit.rs
├── declarations/
│   ├── mod.rs
│   ├── aggregate.rs
│   ├── declaration_lines.rs
│   ├── submission.rs
│   ├── amendments.rs
│   ├── acceptance.rs
│   └── rejection.rs
├── classification/
│   ├── mod.rs
│   ├── hs_reference.rs
│   ├── national_extensions.rs
│   ├── classification_evidence.rs
│   └── binding_rulings.rs
├── valuation/
│   ├── mod.rs
│   ├── transaction_value.rs
│   ├── identical_goods.rs
│   ├── similar_goods.rs
│   ├── deductive_value.rs
│   ├── computed_value.rs
│   ├── fallback_method.rs
│   ├── adjustments.rs
│   └── valuation_evidence.rs
└── assessments/
    ├── mod.rs
    ├── provisional.rs
    ├── final_assessment.rs
    ├── reassessment.rs
    ├── objections.rs
    └── reconciliation.rs
```

Customs valuation shall coordinate the applicable valuation method and evidence. Shared valuation calculations and authoritative duty computations must be delegated to their respective components.

The customs declaration amount may differ from the invoice value and the accounting carrying amount.

### 42\. Tariffs

```text
tariffs/
├── mod.rs
├── schedule_reference.rs
├── applicability.rs
├── classification_mapping.rs
├── preferential_rates.rs
├── general_rates.rs
├── specific_duties.rs
├── compound_duties.rs
├── tariff_rate_quotas.rs
├── exemptions.rs
├── suspensions.rs
├── effective_dates.rs
└── assessment_references.rs
```

Taxation shall calculate applicable duties using validated policy and transaction inputs.

Trade shall not contain an independent customs tax engine.

### 43\. Rules of origin

```text
origin/
├── mod.rs
├── determination.rs
├── non_preferential/
│   ├── mod.rs
│   ├── wholly_obtained.rs
│   ├── substantial_transformation.rs
│   └── evidence.rs
├── preferential/
│   ├── mod.rs
│   ├── tariff_shift.rs
│   ├── regional_value_content.rs
│   ├── specific_processing.rs
│   ├── cumulation.rs
│   ├── tolerance.rs
│   └── minimal_operations.rs
├── production_references.rs
├── material_references.rs
├── supplier_declarations.rs
├── certification.rs
└── verification.rs
```

Country of origin, country of dispatch, country of manufacture and country of purchase must not be treated as interchangeable.

Origin determination shall use versioned agreement-specific rules and authoritative production and costing evidence.

### 44\. Preferential trade

```text
preferential_trade/
├── mod.rs
├── eligibility.rs
├── agreement_resolution.rs
├── origin_requirements.rs
├── direct_transport.rs
├── documentary_requirements.rs
├── preference_claim.rs
├── verification.rs
├── denial.rs
└── retrospective_claim.rs
```

### 45\. Trade measures and restrictions

```text
trade_measures/
├── mod.rs
├── anti_dumping.rs
├── countervailing.rs
├── safeguards.rs
├── quantitative_restrictions.rs
├── quotas.rs
├── technical_barriers.rs
└── sanitary_measures.rs

trade_restrictions/
├── mod.rs
├── prohibited_goods.rs
├── restricted_goods.rs
├── controlled_goods.rs
├── end_use_requirements.rs
├── end_user_requirements.rs
├── sanctions_references.rs
├── embargo_references.rs
├── eligibility.rs
└── escalation.rs
```

Compliance shall provide authoritative regulatory decisions. Missing or outdated restriction evidence must not silently produce permission.

### 46\. Licensing and permits

```text
licensing/
├── mod.rs
├── licence_reference.rs
├── applicability.rs
├── validity.rs
├── conditions.rs
├── quantity_utilisation.rs
├── expiry.rs
└── reconciliation.rs

permits/
├── mod.rs
├── permit_reference.rs
├── requirements.rs
├── authorisation.rs
├── utilisation.rs
├── suspension.rs
└── completion.rs
```

### 47\. Border clearance

```text
border_clearance/
├── mod.rs
├── clearance_case.rs
├── pre_clearance.rs
├── document_submission.rs
├── inspection_status.rs
├── assessment_status.rs
├── authority_hold.rs
├── release_evidence.rs
├── conditional_release.rs
├── post_clearance.rs
└── exceptions.rs
```

An internal approval is not equivalent to official customs clearance.

### 48\. Bonded trade and free trade zones

```text
bonded_trade/
├── mod.rs
├── bonded_arrangement.rs
├── warehouse_reference.rs
├── admission.rs
├── duty_suspension.rs
├── removal.rs
├── discharge.rs
└── reconciliation.rs

free_trade_zones/
├── mod.rs
├── zone_reference.rs
├── admission.rs
├── processing.rs
├── domestic_release.rs
├── reexport.rs
├── eligibility.rs
└── obligations.rs
```

### 49\. Trade facilitation

```text
trade_facilitation/
├── mod.rs
├── single_window.rs
├── authorised_operator.rs
├── advance_rulings.rs
├── simplified_procedures.rs
├── pre_arrival_processing.rs
├── expedited_clearance.rs
└── authority_references.rs
```

### PART XIII — Physical trade coordination

### 50\. Shipment and delivery coordination

```text
shipment_coordination/
├── mod.rs
├── shipment_reference.rs
├── consignment_grouping.rs
├── dispatch_status.rs
├── movement_evidence.rs
├── transshipment.rs
├── split_shipment.rs
├── consolidation.rs
├── delays.rs
└── reconciliation.rs

delivery_coordination/
├── mod.rs
├── delivery_reference.rs
├── delivery_conditions.rs
├── proof_of_delivery.rs
├── partial_delivery.rs
├── failed_delivery.rs
├── delivery_discrepancy.rs
└── completion.rs
```

Logistics remains responsible for actual shipment execution.

Transport remains responsible for actual carriage operations.

### 51\. Inspection and quality

```text
inspection/
├── mod.rs
├── requirements.rs
├── pre_shipment.rs
├── destination.rs
├── customs_inspection.rs
├── inspection_reference.rs
├── findings.rs
└── release_conditions.rs

quality/
├── mod.rs
├── specification_reference.rs
├── conformity.rs
├── quality_evidence.rs
├── grade_discrepancy.rs
├── damaged_goods.rs
├── rejection.rs
└── remediation.rs

acceptance/
├── mod.rs
├── commercial_acceptance.rs
├── conditional_acceptance.rs
├── partial_acceptance.rs
├── rejection.rs
├── acceptance_evidence.rs
└── outstanding_conditions.rs
```

### PART XIV — Trade economics and monetary coordination

### 52\. Landed cost

```text
landed_cost/
├── mod.rs
├── cost_context.rs
├── purchase_value.rs
├── freight_reference.rs
├── insurance_reference.rs
├── duty_reference.rs
├── handling_reference.rs
├── storage_reference.rs
├── other_cost_references.rs
├── allocation_request.rs
├── costing_result.rs
├── provisional_cost.rs
├── final_cost.rs
├── adjustments.rs
└── reconciliation.rs
```

Trade shall assemble eligible cost evidence and request authoritative landed-cost calculations from Costing.

It shall not independently calculate inventory carrying amounts.

### Illustrative landed-cost scenario

Illustrative cost coordination — USD

Goods value

Freight

Insurance

Assessed duty

Other eligible costs

Illustrative total cost

### $13,000.00

Goods

$10,000

Freight

$1,000

Insurance

$200

Duty

$1,500

Other costs

$300

This is an explanatory calculator, not production monetary arithmetic or an authoritative inventory valuation.

### 53\. Taxation coordination

```text
taxation_coordination/
├── mod.rs
├── taxable_event_reference.rs
├── jurisdiction_context.rs
├── customs_duty.rs
├── import_vat.rs
├── excise.rs
├── export_tax.rs
├── withholding.rs
├── exemptions.rs
├── refunds.rs
├── drawback.rs
├── assessment_request.rs
└── assessment_reconciliation.rs
```

### 54\. Currency coordination

```text
currency_coordination/
├── mod.rs
├── transaction_currency.rs
├── invoice_currency.rs
├── settlement_currency.rs
├── customs_currency.rs
├── functional_currency_reference.rs
├── exchange_rate_reference.rs
├── conversion_request.rs
├── exposure_reference.rs
└── reconciliation.rs
```

All monetary operations shall use Vimbai's authoritative shared monetary representation.

The existing six-decimal wire convention shall be preserved where applicable, without imposing six decimal places as a universal internal precision or currency presentation limit.

### PART XV — Trade finance coordination

### 55\. Trade finance

```text
trade_finance/
├── mod.rs
├── financing_requirement.rs
├── instrument_reference.rs
├── instrument_eligibility.rs
├── commercial_conditions.rs
├── coverage.rs
├── utilisation.rs
├── maturity.rs
├── financing_gap.rs
├── amendment_coordination.rs
└── reconciliation.rs
```

The existing Finance trade finance implementation shall remain authoritative for instrument creation, financial terms, fees and instrument status.

### 56\. Documentary credit

```text
documentary_credit/
├── mod.rs
├── credit_reference.rs
├── commercial_requirements.rs
├── shipment_conditions.rs
├── presentation_conditions.rs
├── documentary_matching.rs
├── discrepancies.rs
├── waiver_reference.rs
├── expiry.rs
├── partial_drawings.rs
└── reconciliation.rs
```

The design shall accommodate commercial conditions associated with UCP 600, ISBP and electronic presentation frameworks where contractually applicable.

It must not reproduce copyrighted standards in source code without appropriate rights.

### 57\. Documentary collections

```text
documentary_collection/
├── mod.rs
├── collection_reference.rs
├── documents_against_payment.rs
├── documents_against_acceptance.rs
├── presentation.rs
├── acceptance_reference.rs
├── refusal.rs
└── reconciliation.rs
```

### 58\. Guarantees and receivables finance

```text
guarantees/
├── mod.rs
├── guarantee_reference.rs
├── performance_guarantee.rs
├── advance_payment_guarantee.rs
├── customs_guarantee.rs
├── coverage.rs
├── expiry.rs
└── discharge.rs

receivables_finance/
├── mod.rs
├── receivable_reference.rs
├── factoring_reference.rs
├── forfaiting_reference.rs
├── assignment_reference.rs
├── financing_coverage.rs
├── recourse_conditions.rs
└── reconciliation.rs
```

### 59\. Insurance coordination

```text
insurance_coordination/
├── mod.rs
├── coverage_requirement.rs
├── cargo_policy_reference.rs
├── trade_credit_policy_reference.rs
├── insured_value_reference.rs
├── coverage_period.rs
├── exclusions.rs
├── uninsured_exposure.rs
├── claim_reference.rs
└── reconciliation.rs
```

Insurance shall own underwriting, actuarial models, premiums, policy issuance and claim adjudication.

### 60\. Settlement coordination

```text
settlement_coordination/
├── mod.rs
├── settlement_obligation.rs
├── advance_reference.rs
├── instalment_reference.rs
├── partial_settlement.rs
├── documentary_settlement.rs
├── outstanding_obligation.rs
├── settlement_evidence.rs
├── discrepancies.rs
└── completion.rs
```

Trade shall observe and reconcile authoritative settlement evidence. It shall not become an independent funds-transfer engine.

### PART XVI — Trade credit, exposure and risk

### 61\. Trade credit

```text
trade_credit/
├── mod.rs
├── commercial_credit_terms.rs
├── credit_limit_reference.rs
├── utilisation_reference.rs
├── outstanding_exposure.rs
├── overdue_obligations.rs
├── collateral_reference.rs
├── credit_insurance_reference.rs
└── escalation.rs
```

### 62\. Exposure

```text
exposure/
├── mod.rs
├── aggregate.rs
├── counterparty.rs
├── jurisdiction.rs
├── currency.rs
├── commodity.rs
├── corridor.rs
├── financing.rs
├── uninsured.rs
├── concentration.rs
└── reconciliation.rs
```

### 63\. Trade risk

```text
trade_risk/
├── mod.rs
├── risk_context.rs
├── risk_assessment_reference.rs
├── counterparty_risk.rs
├── country_risk.rs
├── political_risk.rs
├── currency_risk.rs
├── commodity_risk.rs
├── delivery_risk.rs
├── documentary_risk.rs
├── regulatory_risk.rs
├── fraud_indicators.rs
├── concentration_risk.rs
├── disruption_risk.rs
├── mitigation.rs
└── monitoring.rs
```

Risk shall own risk methodologies, scoring, statistical models, stress testing and risk aggregation methodologies.

Trade shall supply commercial exposure and evidence.

A large trade value alone must not determine whether a transaction is low or high risk.

### 64\. Trade compliance

```text
trade_compliance/
├── mod.rs
├── compliance_context.rs
├── requirements.rs
├── assessment_request.rs
├── decision_reference.rs
├── sanctions_screening_reference.rs
├── restricted_goods_reference.rs
├── export_control_reference.rs
├── anti_bribery_reference.rs
├── due_diligence_reference.rs
├── exceptions.rs
├── remediation.rs
└── revalidation.rs
```

### PART XVII — Sustainability and traceability

### 65\. Sustainability

```text
sustainability/
├── mod.rs
├── environmental_reference.rs
├── carbon_border_requirements.rs
├── emissions_evidence.rs
├── responsible_sourcing.rs
├── labour_requirements.rs
├── certification_reference.rs
└── disclosure_coordination.rs
```

Environmental shall own emissions calculation and environmental accounting.

### 66\. Traceability

```text
traceability/
├── mod.rs
├── provenance_chain.rs
├── origin_evidence.rs
├── supplier_references.rs
├── production_references.rs
├── batch_references.rs
├── custody_references.rs
├── transformation_references.rs
├── delivery_references.rs
├── evidence_gaps.rs
└── verification.rs
```

Trade traceability shall support tracing a commercial transaction from origin and sourcing through final acceptance, subject to authorised access.

### PART XVIII — Trade statistics and economics

### 67\. Trade statistics

```text
trade_statistics/
├── mod.rs
├── trade_flows.rs
├── import_statistics.rs
├── export_statistics.rs
├── reexport_statistics.rs
├── commodity_statistics.rs
├── service_statistics.rs
├── partner_statistics.rs
├── corridor_statistics.rs
├── volume_statistics.rs
├── value_statistics.rs
└── methodology_references.rs
```

### 68\. Trade economics

```text
trade_economics/
├── mod.rs
├── trade_balance.rs
├── commercial_margin_reference.rs
├── trade_cost_reference.rs
├── market_concentration.rs
├── diversification.rs
├── terms_of_trade.rs
├── market_access_indicators.rs
├── trade_efficiency.rs
└── scenario_references.rs
```

National trade statistics must not be confused with an individual organisation's trade balances.

Official macroeconomic and balance-of-payments reporting shall use the relevant authoritative public finance, statistical and reporting components.

### PART XIX — Exceptions, disputes and lifecycle

### 69\. Returns and claims

```text
returns/
├── mod.rs
├── return_case.rs
├── original_trade_reference.rs
├── return_authorisation.rs
├── return_shipment_reference.rs
├── customs_return.rs
├── replacement.rs
├── financial_adjustment_reference.rs
└── reconciliation.rs

claims/
├── mod.rs
├── claim_case.rs
├── shortage.rs
├── damage.rs
├── quality_failure.rs
├── non_delivery.rs
├── delayed_delivery.rs
├── documentary_discrepancy.rs
├── insurance_claim_reference.rs
├── compensation_reference.rs
└── resolution.rs
```

### 70\. Disputes

```text
disputes/
├── mod.rs
├── case.rs
├── parties.rs
├── disputed_obligations.rs
├── evidence.rs
├── negotiation.rs
├── mediation_reference.rs
├── arbitration_reference.rs
├── legal_proceeding_reference.rs
├── resolution.rs
└── enforcement_reference.rs
```

### 71\. Cancellation

```text
cancellation/
├── mod.rs
├── request.rs
├── eligibility.rs
├── outstanding_obligations.rs
├── compensation_requirements.rs
├── authority.rs
├── financial_reversal_reference.rs
└── completion.rs
```

Cancellation must not delete historical trade records or previously committed ledger entries.

### 72\. Lifecycle

```text
lifecycle/
├── mod.rs
├── state.rs
├── transitions.rs
├── guards.rs
├── milestones.rs
├── dependencies.rs
├── completion.rs
├── reopening.rs
└── history.rs
```

### Commercial lifecycle

1

Draft

Commercial transaction prepared

2

Validated

Parties, policies and requirements checked

3

Committed

Commercial obligations established

4

In fulfilment

Goods or services being delivered

5

Clearance

Regulatory clearance where applicable

6

Accepted

Commercial acceptance recorded

7

Reconciled

Financial and operational evidence matched

8

Completed

Required obligations discharged

This is a simplified lifecycle. Production processing shall use separate, coordinated state machines for commercial commitments, fulfilment, customs, documentary presentation, acceptance and financial reconciliation.

This prevents a single status from incorrectly representing multiple independent obligations.

### PART XX — Accounting and ledger integration

### 73\. Accounting integration

```text
accounting_integration/
├── mod.rs
├── economic_event_reference.rs
├── commercial_event_mapping.rs
├── recognition_evidence.rs
├── inventory_acquisition.rs
├── goods_disposal.rs
├── service_delivery.rs
├── advance_consideration.rs
├── consignment.rs
├── returns.rs
├── rebates.rs
├── cost_adjustments.rs
├── accounting_request.rs
├── accounting_receipt.rs
└── reconciliation.rs
```

Trade shall provide economic facts and evidence to Accounting.

Accounting shall determine recognition, measurement, classification and the required financial treatment under applicable standards.

### 74\. Financial references

```text
financial_references/
├── mod.rs
├── invoice.rs
├── receivable.rs
├── payable.rs
├── inventory_valuation.rs
├── tax_assessment.rs
├── financing_instrument.rs
├── accounting_event.rs
├── journal_reference.rs
├── ledger_receipt.rs
└── verification_reference.rs
```

Trade shall retain authoritative references rather than copies of the general ledger.

### 75\. End-to-end transaction processing

Consider an importer acquiring merchandise.

| Stage                              | Authoritative component         |
| ---------------------------------- | ------------------------------- |
| Purchase order created             | Purchases                       |
| Commercial transaction established | Trade                           |
| Goods classification referenced    | Catalogue and Common            |
| Import requirements resolved       | Trade and Compliance            |
| Shipment dispatched                | Logistics                       |
| Customs assessment obtained        | Trade and Taxation              |
| Goods received                     | Inventory                       |
| Landed cost calculated             | Costing                         |
| Supplier obligation established    | Payables                        |
| Financial treatment determined     | Accounting                      |
| Journal committed                  | Ledger Services and Ledger Core |
| Trade records reconciled           | Trade                           |
| Financial reports refreshed        | Accounting and Reporting        |

Each event shall be processed when the relevant recognition and validation conditions are satisfied.

Users shall not have to wait for month-end or year-end closing to view current financial information.

However, an unfulfilled commercial order must not automatically be recognised as revenue or an expense merely because immediate processing is supported.

### 76\. Ledger guarantees

Trade integration shall preserve all existing ledger requirements:

* Atomicity.

* Consistency.

* Isolation.

* Durability.

* Immutability.

* Determinism.

* Idempotency.

* Traceability.

* Recoverability.

* Independent verification.

These guarantees shall be obtained through the authoritative ledger and persistence architecture, not a duplicate implementation inside Trade.

### PART XXI — Reconciliation, controls and evidence

### 77\. Reconciliation

```text
reconciliation/
├── mod.rs
├── case.rs
├── order_matching.rs
├── shipment_matching.rs
├── quantity_matching.rs
├── invoice_matching.rs
├── customs_matching.rs
├── landed_cost_matching.rs
├── settlement_matching.rs
├── instrument_matching.rs
├── ledger_receipt_matching.rs
├── discrepancies.rs
├── resolution.rs
└── verification.rs
```

Reconciliation shall distinguish exact matches, permitted tolerances, missing evidence, unresolved discrepancies and rejected matches.

### 78\. Controls and approvals

```text
controls/
├── mod.rs
├── control_context.rs
├── segregation_of_duties.rs
├── commercial_authority.rs
├── quantity_controls.rs
├── value_controls.rs
├── documentary_controls.rs
├── clearance_controls.rs
├── duplicate_detection.rs
├── exception_controls.rs
└── override_evidence.rs

approvals/
├── mod.rs
├── approval_requirement.rs
├── approval_request.rs
├── authority_reference.rs
├── decision_reference.rs
├── conditional_approval.rs
├── rejection.rs
├── expiry.rs
└── revocation.rs
```

Generic approval execution remains within Workflow. Security remains authoritative for access and permission decisions.

### 79\. Evidence

```text
evidence/
├── mod.rs
├── evidence_reference.rs
├── provenance.rs
├── source_authority.rs
├── integrity_reference.rs
├── timestamp_reference.rs
├── chain_of_custody.rs
├── decision_evidence.rs
├── regulatory_evidence.rs
├── commercial_evidence.rs
├── retention_reference.rs
└── verification.rs
```

Every material decision shall be traceable to its inputs, policy version, responsible authority and effective time.

### PART XXII — Intelligence without mandatory AI

### 80\. Trade intelligence

```text
intelligence/
├── mod.rs
├── rules/
│   ├── mod.rs
│   ├── registry.rs
│   ├── evaluation.rs
│   └── explanations.rs
├── detection/
│   ├── mod.rs
│   ├── duplicate_trade.rs
│   ├── quantity_discrepancy.rs
│   ├── document_discrepancy.rs
│   ├── price_discrepancy.rs
│   ├── expired_permit.rs
│   └── missing_evidence.rs
├── opportunities/
│   ├── mod.rs
│   ├── preferential_eligibility.rs
│   ├── cost_improvement.rs
│   ├── market_diversification.rs
│   └── documentation_improvement.rs
└── recommendations/
    ├── mod.rs
    ├── recommendation.rs
    ├── evidence.rs
    ├── confidence.rs
    └── limitations.rs
```

Vimbai shall be capable of generating useful trade insights without requiring an external AI model.

Examples include identifying expiring import permits, duplicate commercial invoices, unexplained price differences, incomplete origin evidence and potentially applicable preferential trade arrangements.

Recommendations must be explainable and must not silently authorise transactions.

### PART XXIII — Queries, projections and reporting

### 81\. Queries

```text
queries/
├── mod.rs
├── transaction.rs
├── transactions.rs
├── imports.rs
├── exports.rs
├── consignments.rs
├── counterparties.rs
├── outstanding_obligations.rs
├── documentary_status.rs
├── clearance_status.rs
├── trade_exposure.rs
├── historical.rs
├── filtering.rs
├── pagination.rs
└── authorisation.rs
```

No fixed record-count ceiling shall silently truncate a complete trade result.

### 82\. Projections

```text
projections/
├── mod.rs
├── transaction_summary.rs
├── import_register.rs
├── export_register.rs
├── trade_pipeline.rs
├── documentary_register.rs
├── customs_register.rs
├── outstanding_commitments.rs
├── trade_finance_summary.rs
├── corridor_summary.rs
├── reconciliation_status.rs
├── checkpoints.rs
├── freshness.rs
└── rebuild.rs
```

Projections shall be rebuildable from authoritative records and must expose their freshness.

### 83\. Metrics

```text
metrics/
├── mod.rs
├── trade_volume.rs
├── trade_value.rs
├── fulfilment_rate.rs
├── clearance_duration.rs
├── delivery_duration.rs
├── documentary_accuracy.rs
├── dispute_frequency.rs
├── reconciliation_rate.rs
├── cost_indicators.rs
└── exposure_indicators.rs
```

Metrics must specify units, currency, methodology, population and observation period.

### Illustrative trade dashboard

Example organisation · Synthetic data

Imports this year

### $1.25M

Exports this year

### $1.80M

Trade balance

### +$550k

Active transactions

### 148

Monthly trade value

Awaiting customs clearance

12

Document discrepancies

4

Reconciliation completed

98.4%

The Trade crate supplies authorised commercial projections. Reporting and the application UI own their presentation.

### PART XXIV — Events and persistence

### 84\. Events

```text
events/
├── mod.rs
├── envelope.rs
├── classification.rs
├── versioning.rs
├── commercial.rs
├── import.rs
├── export.rs
├── customs.rs
├── documentary.rs
├── fulfilment.rs
├── acceptance.rs
├── dispute.rs
├── reconciliation.rs
└── publication_contract.rs
```

Proposed domain events include:

```text
TradeCreated
TradeValidated
TradeCommitted
TradeAmended
TradeSuspended
TradeCancelled
ImportRegistered
ExportRegistered
OriginDetermined
TradeDocumentPresented
TradeDocumentRejected
CustomsDeclarationAccepted
CustomsAssessmentRecorded
CustomsReleaseRecorded
TradeShipmentDispatched
TradeDeliveryAccepted
TradeDiscrepancyDetected
TradeReconciliationCompleted
TradeCompleted
```

Generic event transport, delivery guarantees and infrastructure belong to the existing platform and runtime architecture.

### 85\. Persistence

```text
persistence/
├── mod.rs
├── repository_contract.rs
├── record_mapping.rs
├── record_kinds.rs
├── aggregate_repository.rs
├── document_reference_repository.rs
├── obligation_repository.rs
├── evidence_repository.rs
├── revision_control.rs
├── transaction_boundary.rs
├── indexes.rs
├── checkpoints.rs
└── consistency.rs
```

The existing storage abstraction shall be reused.

Trade must not introduce independent SQLite and PostgreSQL database engines.

Database-specific optimisations belong in approved persistence providers.

### PART XXV — Integration and interoperability

### 86\. Integration

```text
integration/
├── mod.rs
├── contracts.rs
├── capabilities.rs
├── requests.rs
├── responses.rs
├── accounting.rs
├── catalogue.rs
├── contracts_domain.rs
├── costing.rs
├── inventory.rs
├── sales.rs
├── purchases.rs
├── procurement.rs
├── logistics.rs
├── transport.rs
├── finance.rs
├── treasury.rs
├── banking.rs
├── taxation.rs
├── insurance.rs
├── risk.rs
├── compliance.rs
├── identity.rs
├── security.rs
├── reporting.rs
└── workflow.rs
```

These modules represent Trade-owned integration contracts and mappings, not independent implementations or permission to introduce circular sibling-domain dependencies.

### 87\. Interoperability

```text
interoperability/
├── mod.rs
├── capabilities.rs
├── mapping.rs
├── validation.rs
├── import/
│   ├── mod.rs
│   ├── csv.rs
│   ├── structured_records.rs
│   └── legacy_records.rs
├── export/
│   ├── mod.rs
│   ├── structured_records.rs
│   ├── trade_documents.rs
│   └── evidence_package.rs
└── standards/
    ├── mod.rs
    ├── wco_data_model.rs
    ├── un_cefact.rs
    ├── edifact.rs
    ├── ubl.rs
    └── jurisdiction_profiles.rs
```

The architecture shall accommodate international trade data standards and jurisdiction-specific interfaces.

External networking, authentication, file parsing infrastructure and customs gateway adapters shall remain in their appropriate integration components.

### PART XXVI — Offline-first and distributed operation

### 88\. Offline operation

```text
offline/
├── mod.rs
├── capabilities.rs
├── local_drafts.rs
├── local_validation.rs
├── cached_policy_reference.rs
├── policy_freshness.rs
├── pending_authorisation.rs
├── pending_clearance.rs
├── deferred_operations.rs
├── provisional_status.rs
└── reconnection.rs
```

| Operation                           | Offline behaviour                      |
| ----------------------------------- | -------------------------------------- |
| Create trade draft                  | Supported                              |
| Record local evidence               | Supported                              |
| Review cached trade records         | Supported with authorisation           |
| Prepare customs declaration         | Supported                              |
| Confirm official customs clearance  | Requires authoritative evidence        |
| Obtain current sanctions assessment | Requires sufficiently current evidence |
| Record delivery evidence            | Supported, subject to verification     |
| Reconcile external settlement       | Pending authoritative evidence         |

Offline operation must not fabricate regulatory approvals or external financial confirmations.

### 89\. Synchronisation

```text
synchronisation/
├── mod.rs
├── revision.rs
├── change_set.rs
├── dependencies.rs
├── conflict_detection.rs
├── conflict_classification.rs
├── merge_policy.rs
├── authoritative_resolution.rs
├── evidence_conflicts.rs
├── duplicate_suppression.rs
└── reconciliation.rs
```

Financially or legally significant conflicts must not be resolved using unrestricted last-write-wins behaviour.

### 90\. Concurrency

```text
concurrency/
├── mod.rs
├── aggregate_revision.rs
├── optimistic_control.rs
├── transition_guards.rs
├── obligation_reservation.rs
├── quantity_reservation_reference.rs
├── idempotency.rs
├── contention.rs
├── retry_safety.rs
└── conflict_resolution.rs
```

Concurrency controls shall prevent:

* Double fulfilment of the same obligation.

* Duplicate use of a trade licence.

* Conflicting amendments.

* Duplicate financial processing requests.

* Acceptance of stale commercial revisions.

* Multiple completion events for one obligation.

### 91\. Distributed trade

```text
distributed/
├── mod.rs
├── operation_identity.rs
├── coordination_contract.rs
├── ownership.rs
├── partition_context.rs
├── cross_partition_trade.rs
├── distributed_obligations.rs
├── saga_state.rs
├── compensation.rs
├── checkpoints.rs
└── reconciliation.rs
```

Trade shall define its distributed business invariants. Generic distributed execution, consensus and scheduling remain outside the domain.

### 92\. Federation

```text
federation/
├── mod.rs
├── participant_reference.rs
├── trust_context.rs
├── shared_trade_reference.rs
├── selective_disclosure.rs
├── cross_organisation_evidence.rs
├── external_attestation.rs
├── acknowledgement.rs
└── reconciliation.rs
```

Two independent organisations may share a commercial transaction without sharing their entire Books, financial records or private commercial information.

### PART XXVII — Resilience and recovery

### 93\. Resilience

```text
resilience/
├── mod.rs
├── failure_classification.rs
├── dependency_availability.rs
├── degraded_capabilities.rs
├── pending_operations.rs
├── retry_policy_reference.rs
├── isolation.rs
├── compensation_requirements.rs
└── escalation.rs
```

### 94\. Recovery

```text
recovery/
├── mod.rs
├── interrupted_transactions.rs
├── pending_financial_requests.rs
├── missing_receipts.rs
├── orphaned_references.rs
├── projection_rebuild.rs
├── checkpoint_recovery.rs
├── reconciliation_recovery.rs
├── quarantine.rs
└── recovery_verification.rs
```

If Accounting commits a financial transaction but Trade crashes before recording the receipt, recovery shall retrieve and reconcile the existing authoritative result rather than issue a second financial transaction.

### PART XXVIII — Security and privacy

### 95\. Security

```text
security/
├── mod.rs
├── access_context.rs
├── resource_classification.rs
├── permission_requirements.rs
├── book_isolation.rs
├── organisation_isolation.rs
├── counterparty_isolation.rs
├── evidence_access.rs
├── approval_requirements.rs
├── security_decision_reference.rs
├── replay_protection_requirements.rs
├── sensitive_operations.rs
└── incident_references.rs
```

Trade shall integrate with Vimbai's zero-trust security architecture.

Client-supplied claims of identity, authority or clearance shall not be accepted as authoritative proof.

### 96\. Privacy

```text
privacy/
├── mod.rs
├── commercial_confidentiality.rs
├── personal_data_references.rs
├── data_minimisation.rs
├── selective_disclosure.rs
├── redaction_requirements.rs
├── retention_requirements.rs
├── jurisdiction_requirements.rs
└── disclosure_evidence.rs
```

A buyer must not automatically receive access to a seller's supplier costs, margins, unrelated customers or internal financial records.

### PART XXIX — Compatibility and migration

### 97\. Compatibility

```text
compatibility/
├── mod.rs
├── schema_versions.rs
├── event_versions.rs
├── legacy_trade_references.rs
├── legacy_instrument_references.rs
├── legacy_document_references.rs
├── capability_negotiation.rs
└── deprecated_contracts.rs
```

### 98\. Migration

```text
migration/
├── mod.rs
├── discovery.rs
├── source_inventory.rs
├── mapping.rs
├── validation.rs
├── identity_preservation.rs
├── trade_instrument_linking.rs
├── historical_order_linking.rs
├── financial_reference_linking.rs
├── duplicate_detection.rs
├── quarantine.rs
├── cutover.rs
├── rollback.rs
└── verification.rs
```

### Existing implementation migration policy

The existing `TRADE_INSTRUMENT` records shall not be blindly transferred into the new Trade crate.

They shall remain under Finance ownership and be linked to the relevant Trade aggregates.

Similarly, existing `TRADING_ACCOUNT` records shall remain under Accounting ownership.

Migration shall preserve historical identifiers, values, currencies, dates, evidence and financial references.

Historical financial transactions must not be reposted merely because the Trade crate is introduced.

### PART XXX — Performance engineering

### 99\. Performance

```text
performance_engineering/
├── mod.rs
├── workload_profiles.rs
├── query_requirements.rs
├── index_requirements.rs
├── batch_processing.rs
├── streaming.rs
├── incremental_projection.rs
├── resource_requirements.rs
├── backpressure_contract.rs
├── large_transactions.rs
└── performance_evidence.rs
```

The crate shall support resource-constrained devices and large distributed deployments through configurable execution profiles.

| Deployment              | Target characteristics                       |
| ----------------------- | -------------------------------------------- |
| Offline mobile          | Small local records and deferred integration |
| Individual trader       | Lightweight trade management                 |
| Small enterprise        | Multiple orders and consignments             |
| Large enterprise        | Concurrent multi-department processing       |
| Multinational           | Multi-jurisdiction and multi-currency trade  |
| Federated organisations | Selective cross-organisation coordination    |

These are architectural targets, not measured performance claims.

### PART XXXI — Configuration and reference data

### 100\. Configuration structure

```text
config/
├── README.md
├── capabilities/
│   ├── individual.toml
│   ├── sole_trader.toml
│   ├── company.toml
│   └── enterprise.toml
├── policies/
│   ├── commercial.schema.json
│   ├── documentary.schema.json
│   ├── jurisdiction.schema.json
│   └── offline.schema.json
└── deployment/
    ├── constrained.toml
    ├── standard.toml
    └── distributed.toml
```

Configuration examples shall not be treated as universal legal or regulatory policy.

### 101\. Reference data

```text
reference_data/
├── README.md
├── manifest.json
├── commercial_terms/
│   ├── registry.json
│   └── editions/
├── customs_procedures/
│   ├── registry.json
│   └── jurisdiction_mappings/
├── documentary_requirements/
│   ├── registry.json
│   └── profiles/
├── trade_agreements/
│   ├── registry.json
│   ├── applicability/
│   └── effective_versions/
└── provenance/
    ├── sources.json
    ├── licences.json
    └── checksums.json
```

Universal currencies, countries, commodities, measurement units and classifications shall remain in their authoritative common registries.

Reference data must carry provenance, licensing information, validity dates and integrity evidence.

### 102\. Schemas

```text
schemas/
├── trade_transaction.schema.json
├── trade_line.schema.json
├── trade_participant.schema.json
├── trade_commitment.schema.json
├── trade_document_reference.schema.json
├── customs_declaration.schema.json
├── origin_determination.schema.json
├── clearance_evidence.schema.json
├── trade_discrepancy.schema.json
├── trade_event.schema.json
└── trade_projection.schema.json
```

### PART XXXII — Verification and testing

### 103\. Internal verification

```text
src/verification/
├── mod.rs
├── invariants.rs
├── transaction_verifier.rs
├── obligation_verifier.rs
├── evidence_verifier.rs
├── origin_verifier.rs
├── clearance_verifier.rs
├── financial_reference_verifier.rs
├── reconciliation_verifier.rs
├── deterministic_replay.rs
└── verification_result.rs
```

### 104\. Test structure

```text
tests/
├── common/
│   ├── mod.rs
│   ├── builders.rs
│   └── fixtures.rs
├── foundation.rs
├── transactions.rs
├── domestic_trade.rs
├── international_trade.rs
├── imports.rs
├── exports.rs
├── reexports.rs
├── transit.rs
├── barter.rs
├── consignment.rs
├── commercial_terms.rs
├── trade_documents.rs
├── customs.rs
├── tariffs.rs
├── origin.rs
├── preferential_trade.rs
├── trade_finance.rs
├── landed_cost_integration.rs
├── accounting_integration.rs
├── ledger_integration.rs
├── reconciliation.rs
├── security.rs
├── privacy.rs
├── offline.rs
├── synchronisation.rs
├── concurrency.rs
├── distributed.rs
├── federation.rs
├── recovery.rs
├── migration.rs
├── interoperability.rs
├── property_tests.rs
└── end_to_end.rs
```

### 105\. Independent verification

```text
verification/
├── README.md
├── invariant_matrix.md
├── requirements_traceability.md
├── conformance/
│   ├── commercial_cases.json
│   ├── customs_cases.json
│   ├── origin_cases.json
│   └── reconciliation_cases.json
├── deterministic_replay/
├── backend_conformance/
├── fault_injection/
├── security_verification/
└── readiness/
    ├── D0.md
    ├── D1.md
    ├── D2.md
    ├── D3.md
    └── D4.md
```

### 106\. Benchmarks

```text
benches/
├── transaction_creation.rs
├── transaction_validation.rs
├── bulk_import.rs
├── documentary_matching.rs
├── origin_evaluation.rs
├── trade_reconciliation.rs
├── projection_rebuild.rs
├── concurrent_processing.rs
└── large_trade_portfolio.rs
```

Benchmarks must report throughput, latency distributions, memory consumption, contention, failure rates and workload characteristics.

### PART XXXIII — Mandatory invariants

### 107\. Trade invariants

| ID      | Requirement                                                      |
| ------- | ---------------------------------------------------------------- |
| TRD-001 | Every trade has a stable identity.                               |
| TRD-002 | Every trade is associated with an authorised Book.               |
| TRD-003 | Organisation boundaries must be preserved.                       |
| TRD-004 | Every material amendment creates a traceable revision.           |
| TRD-005 | Historical evidence must remain verifiable.                      |
| TRD-006 | Duplicate commands must not duplicate obligations.               |
| TRD-007 | Invalid lifecycle transitions must be rejected.                  |
| TRD-008 | Missing evidence must not become fabricated evidence.            |
| TRD-009 | Monetary values must use authoritative exact arithmetic.         |
| TRD-010 | Currency identity must accompany monetary values.                |
| TRD-011 | Quantities must carry applicable units.                          |
| TRD-012 | Incompatible units must not be aggregated.                       |
| TRD-013 | Trade must not directly mutate ledger balances.                  |
| TRD-014 | Trade must not create independent financial postings.            |
| TRD-015 | Trade must not duplicate authoritative invoices.                 |
| TRD-016 | Trade must not independently mutate inventory.                   |
| TRD-017 | Commercial value must not be counted twice.                      |
| TRD-018 | Partial fulfilment must preserve outstanding quantities.         |
| TRD-019 | Over-delivery requires explicit treatment.                       |
| TRD-020 | Cancellation must preserve historical transactions.              |
| TRD-021 | Regulatory decisions require authoritative evidence.             |
| TRD-022 | Internal approval is not customs clearance.                      |
| TRD-023 | Origin must be supported by applicable evidence.                 |
| TRD-024 | Preferential eligibility must be independently verifiable.       |
| TRD-025 | Policy versions must be recorded.                                |
| TRD-026 | Policy changes must not silently rewrite history.                |
| TRD-027 | Expired authorisations must not be treated as valid.             |
| TRD-028 | Permit utilisation must not exceed authorised quantities.        |
| TRD-029 | Unknown restriction status must not silently permit trade.       |
| TRD-030 | Document amendments must preserve provenance.                    |
| TRD-031 | Extracted document data must be validated.                       |
| TRD-032 | Financial references must resolve to authoritative records.      |
| TRD-033 | Recovery must not duplicate financial requests.                  |
| TRD-034 | Trade completion requires applicable obligations to be resolved. |
| TRD-035 | Risk transfer and ownership transfer must remain distinct.       |
| TRD-036 | Delivery and accounting recognition must remain distinct.        |
| TRD-037 | Offline operations must disclose provisional status.             |
| TRD-038 | Synchronisation must preserve commercial invariants.             |
| TRD-039 | Concurrent amendments must detect stale revisions.               |
| TRD-040 | Cross-organisation disclosures require authorisation.            |
| TRD-041 | Confidential commercial information must be protected.           |
| TRD-042 | Projections must expose their freshness.                         |
| TRD-043 | Projections must be independently rebuildable.                   |
| TRD-044 | Reconciliation differences must remain visible.                  |
| TRD-045 | Business limits must be policy-driven.                           |
| TRD-046 | Unsupported capabilities must be explicitly reported.            |
| TRD-047 | Migration must preserve authoritative financial history.         |
| TRD-048 | Deterministic operations must be reproducible.                   |
| TRD-049 | Safe Rust must be enforced.                                      |
| TRD-050 | Production readiness must be supported by evidence.              |

### PART XXXIV — Implementation requirements

### 108\. Cargo manifest

The following is a proposed minimal starting manifest, subject to workspace dependency reconciliation.

```toml
[package]
name = "vimbai_service_trade"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
vimbai_common = { workspace = true }
vimbai_store = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }

[lints]
workspace = true
```

The workspace must be inspected before accepting these exact inherited declarations.

No dependency shall be introduced merely to populate the proposed directory structure.

### 109\. Library entry point

```rust
#![forbid(unsafe_code)]

//! Vimbai Trade domain.
//!
//! Owns commercial trade transactions,
//! obligations, trade-specific regulatory
//! coordination and reconciliation.
//!
//! Does not own accounting recognition,
//! financial postings, inventory balances,
//! financial instruments or generic
//! infrastructure.

pub mod foundation;
pub mod context;
pub mod policies;
pub mod transactions;
pub mod commercial_terms;
pub mod trade_documents;
pub mod lifecycle;
pub mod reconciliation;
pub mod integration;
pub mod verification;
```

This represents the initial implementation slice. Additional modules shall be exported only as their working implementations are introduced.

### PART XXXV — Implementation roadmap

### 110\. Implementation sequence

| Phase | Deliverable                                 |
| ----- | ------------------------------------------- |
| 1     | Repository and architectural reconciliation |
| 2     | Trade ownership contracts                   |
| 3     | Workspace and dependency integration        |
| 4     | Foundation and validated identifiers        |
| 5     | Book and organisation context               |
| 6     | Transaction aggregate                       |
| 7     | Commercial commitments                      |
| 8     | Lifecycle and revision control              |
| 9     | Domestic trade                              |
| 10    | Sales and Purchases integration             |
| 11    | Catalogue and Inventory integration         |
| 12    | Commercial terms                            |
| 13    | Trade documentation                         |
| 14    | Import and export coordination              |
| 15    | Customs procedures                          |
| 16    | Tariff coordination                         |
| 17    | Origin determination                        |
| 18    | Preferential trade                          |
| 19    | Licensing and permits                       |
| 20    | Logistics and Transport integration         |
| 21    | Landed-cost coordination                    |
| 22    | Taxation integration                        |
| 23    | Existing Finance instrument integration     |
| 24    | Insurance and Risk integration              |
| 25    | Accounting and ledger integration           |
| 26    | Reconciliation                              |
| 27    | Trade intelligence                          |
| 28    | Queries and projections                     |
| 29    | Offline processing                          |
| 30    | Synchronisation and concurrency             |
| 31    | Distributed and federated processing        |
| 32    | Security and privacy verification           |
| 33    | Failure injection and recovery              |
| 34    | Migration and compatibility                 |
| 35    | Performance and backend conformance         |
| 36    | Independent verification and D4 assessment  |

### 111\. First end-to-end implementation slice

The first working implementation should demonstrate a complete merchandise trade:

* Establish an authorised trade transaction from an existing purchase order.

* Reference catalogue goods and agreed commercial terms.

* Resolve applicable commercial and regulatory requirements.

* Record shipment and delivery evidence.

* Obtain authoritative customs and tax assessments where applicable.

* Request landed-cost processing.

* Confirm authoritative inventory receipt.

* Submit economic facts to Accounting.

* Obtain and verify the committed ledger receipt.

* Reconcile commercial, inventory and financial references.

* Expose updated trade and financial projections.

* Demonstrate crash recovery without duplicate processing.

This vertical slice shall be completed before attempting to implement every specialised trade model.

### PART XXXVI — D4 readiness requirements

### 112\. Acceptance checklist

The following checklist represents required evidence, not completed implementation.

### Trade readiness assessment

0/27

Manual evidence checklist. Checking an item does not constitute technical certification.

Repository governance and ADRs reconciled

Workspace builds successfully

Safe Rust enforcement verified

No duplicated domain ownership

Authoritative Money integration

Domestic trade operational end to end

International trade operational end to end

Customs and origin policy validation

Trade finance integration verified

Inventory and Costing integration verified

Accounting and ledger integration verified

Book and organisation isolation verified

Zero-trust enforcement verified

Idempotency verified

Concurrent processing verified

Offline processing verified

Synchronisation conflicts verified

Distributed processing verified

Crash recovery verified

SQLite and PostgreSQL conformance verified

Historical migration verified

Independent reconciliation verified

Performance benchmarks completed

Security and privacy assessment completed

No placeholder implementations

Requirements traceability completed

Independent D4 assessment completed

Copy assessment checklist

### PART XXXVII — Final architectural position

### 113\. What the Trade crate shall become

The Trade crate shall become Vimbai's unified commercial trade coordination domain, capable of serving local traders, importers, exporters, wholesalers, retailers, manufacturers, agricultural producers, multinational companies and public institutions.

It shall connect commercial commitments, physical fulfilment, regulatory requirements, documentary evidence and financial consequences into a coherent and continuously verifiable lifecycle.

It shall be powerful enough to coordinate complex international trade while remaining lightweight enough for an individual trader operating offline on a mobile device.

Its architecture shall support expansion into new industries, jurisdictions, trade agreements and commercial arrangements without rewriting its foundational transaction engine.

Most importantly, it shall preserve the separation of responsibilities:

Trade manages commercial exchange. Sales and Purchases manage orders. Logistics manages movement. Inventory manages stock. Costing manages costs. Finance manages instruments. Accounting manages financial recognition. Ledger Core maintains authoritative financial truth.

### 114\. Repository verification status and limitations

| Verification activity                           | Status              |
| ----------------------------------------------- | ------------------- |
| Repository commit identified                    | Verified            |
| Trade directory existence checked               | Absent              |
| Complete domain directory inventory             | Inspected           |
| Existing trade finance source                   | Partially inspected |
| Existing trading account source                 | Partially inspected |
| Repository governance document                  | Partially inspected |
| Complete neighbouring design reconciliation     | Pending             |
| Full ADR and workspace dependency audit         | Pending             |
| Branch, issue, PR and work-claim reconciliation | Pending             |
| Rust implementation                             | Not performed       |
| Compilation and testing                         | Not performed       |
| Repository changes                              | None                |

The repository inspection establishes that this is a new domain rather than an expansion of an existing Trade implementation. The proposed architecture deliberately reuses existing Finance and Accounting functionality.

A complete governance, dependency and neighbouring-domain audit remains necessary before this document can be accepted as a normative implementation specification under the repository's `AGENTS.md`.

Recommended design location:

```text
rust/crates/domains/trade/TRADE-DESIGN.md
```

Target: A sovereign, secure, scalable, deterministic, offline-first and independently verifiable commercial trade domain, integrated with Vimbai's existing financial infrastructure without duplicating Ledger Core or other authoritative crates.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/trade/TRADE-DESIGN.md:1337](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/trade/TRADE-DESIGN.md#L1337).

Observed source: Pinned owner master names Border clearance as a separate boundary. Original archive distinguishes administrative declaration, independently issued clearance documents and financial receipt evidence; no contact with authorities or legal ruling.

Required boundary: An ordinary stationery consignment report retains separate declaration-document, independently issued clearance and receipt references at exact edition; transport arrival and administrative local status do not qualify external clearance or financial outcome.

**File-specific proposed acceptance (NotRun):** Fictional stationery consignment C has arrival note, submitted declaration document reference and no independently issued clearance report. Reader shows all separate statuses with clearance and settlement unresolved, no external contact, release action or financial effect.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns trade case evidence, declaration versioning and clearance qualification.

## Does not own

This file does not own stock, ledger, disclosure or outside authority decisions assigned to another owner.

## Invariants

Revision 63 source observation at 2187ba166dcc (blob a8f371a37dcc21642c1c9042bc3818c178aa364a): Trade has standalone design and separate intended verification directory.

Proposed qualified behavior: Join only qualified customs or trade owner evidence, never assume government clearance by logistics status or an internal exception record.

Revision 52 source observation at 2187ba166dcc (blob a8f371a37dcc21642c1c9042bc3818c178aa364a): Trade directory is design-only; instrument compatibility remains in Finance.

Proposed readiness behavior: Separate shipment, evidence review, confirmed instrument settlement and allocation; one local status cannot qualify all.

Revision 32 source observation at 2187ba166dcc (blob a8f371a37dcc21642c1c9042bc3818c178aa364a): The Trade directory at the pin contains this design only; Finance retains its independent trade instrument service.
Proposed protected behavior: Require authorized scope, immutable consignment and document editions, trusted declaration and clearance evidence, and approved qualification policy. Missing or stale evidence holds release for review. Trade instrument presentation, carrier movement, customs acceptance, financial liability and external settlement stay separate.

## Integration

```text
authorized shipment or trade evidence
   ↓
scoped logistics, transport or trade interface
   ↓
authorized operational and financial consumers
```

## Scalability

No semantic limit is imposed on eligible shipments, lines, legs or exact quantity precision. Bound staged work explicitly.

## Determinism

Freeze authority evidence versions and sort transitions by committed sequence and stable identity.

## Resource safety

Use Safe Rust and native concurrency. Recover original outcomes without discarding held evidence.

## Errors

Distinguish refusal, stale/conflicting evidence, incomplete coverage and unknown outcome.

## Serialization

Encode scoped consignment/leg, quantities, condition and cut, independent evidence kind, exact source version and owner receipt.

Carry stable scope, exact units/amounts and immutable source/cut revisions. Separate physical, contractual and financial receipts.

Carry scoped declaration ID, evidence digests, clearance cut and explicitly blocked fields. Do not claim a current legal tariff under this design.

## Testing

Proposed acceptance IDs DLX12, DLX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OP05, OP06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs LT06, LT07, LT08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---




#### Revision 83: Trade clearance, landed cost and documentary settlement

**Status:** planned; LT83 cases NotRun. Trade is design-only at the pin. Legacy Finance behavior remains compatibility evidence, not actual linked settlement.

Model proposed declaration, submitted artifact, authority decision, conditional/partial release, receipt and financial results with independent typed states. Technical acknowledgement is not clearance. A verified release for seven units retains the three remaining under their own applicable hold. No module contacts authorities, instructs funds or issues independent legal conclusions. Bind every authority proof to exact quantity, shipment/route, issuer, version and effective time.

Landed cost uses unique qualified components, exact native amounts and approved Costing allocation profile. For 70 goods, 10 freight and 5 handling with required duty unknown, show known 85 and incomplete, not final 85. Conserve allocation exactly per currency, keep duplicate sources barred, and check independently admitted rate/fees on translation. Corrections append revisions and Accounting independently determines recognition and posting.

Documentary presentation, waiver, independently observed settlement, liability application and posting are different. Preserve legacy paid state without qualifying it. A confirmed amount of 60 against 100 reduces qualified open amount to 40 only after committed application. Save operation and material digest with durable outcome, check exact scope/evidence and resolve uncertainty by original ID. Record authorized disclosure independently; a source document link is not an access grant. Activate only after relationship, completeness, independent authority and replay tests.
