**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI INVENTORY

### Comprehensive domain architecture and engineering design specification

Target document: `INVENTORY-DESIGN.md`

Vimbai Inventory shall become a universal inventory, stock, materials, goods, supplies, commodities and physical resource management domain capable of serving individuals, households, sole traders, retailers, manufacturers, wholesalers, agricultural enterprises, transportation operators, hospitals, governments, humanitarian organisations and multinational enterprises.

It shall manage inventory throughout its entire operational lifecycle, from acquisition, receipt and storage through reservation, movement, transformation, consumption, sale, return, reconciliation and disposal.

Every authorised inventory operation with financial consequences shall be processed through the appropriate financial domains and Accounting, with Ledger Core remaining the sole authority for financial commitments.

Inventory shall not become another financial ledger, catalogue, accounting engine, costing engine, transportation system, document management system or security engine.

| Specification                   | Definition                                        |
| ------------------------------- | ------------------------------------------------- |
| Target directory                | rust/crates/domains/inventory/                    |
| Proposed package                | vimbai_service_inventory                          |
| Architectural layer             | Domain                                            |
| Master design                   | INVENTORY-DESIGN.md                               |
| Normative contract              | INVENTORY-CONTRACT.md                             |
| Target design readiness         | D4                                                |
| Implementation                  | Safe Rust                                         |
| Architecture                    | Modular, offline-first, distributed and federated |
| Deployment                      | Local, self-hosted, cloud and hybrid              |
| Operational stock authority     | Inventory                                         |
| Product and service authority   | Catalogue                                         |
| Financial recognition authority | Accounting                                        |
| Financial commitment authority  | Ledger Core                                       |
| Scalability                     | Individual items to international supply networks |
| Business limits                 | No arbitrary hardcoded ceilings                   |
| Design status                   | Proposed, pending contract reconciliation         |

### PART I — Repository verification

### 1\. Actual repository inspection

I accessed the Vimbai repository through the Mukandara Repository Manager before writing this specification.

The repository snapshot inspected is:

```text
334d4cda4484029fcb7ffbea7570813c8f456b80
```

[View the inspected repository](https://github.com/Benwellonedge28/Vimbai/tree/334d4cda4484029fcb7ffbea7570813c8f456b80)

The directory request for:

```text
rust/crates/domains/inventory/
```

returned:

```text
directory_missing:
The directory does not exist at this commit.
```

The complete workspace manifest confirms that Inventory is not currently registered as an independent crate.

However, unlike a completely new domain, Vimbai already contains inventory valuation functionality inside the Assets crate.

```text
rust/crates/domains/assets/src/inventory.rs
```

This existing functionality must be reconciled, strengthened and migrated to its appropriate authoritative owner rather than duplicated.

### 2\. Existing inventory implementation

I read the complete existing `inventory.rs` source, including its tests.

| Property                   | Verified result                          |
| -------------------------- | ---------------------------------------- |
| Source path                | assets/src/inventory.rs                  |
| Source length              | 5,996 characters                         |
| Blob SHA                   | 77c955ec1df552491d583cafdcb2c4235c9e56d1 |
| FIFO                       | Implemented                              |
| LIFO                       | Implemented                              |
| Weighted average           | Implemented                              |
| Cost of goods sold         | Implemented                              |
| Ending inventory quantity  | Implemented                              |
| Ending inventory valuation | Implemented                              |
| Sales revenue calculation  | Implemented                              |
| Gross profit calculation   | Implemented                              |
| Gross margin calculation   | Implemented                              |
| Unit tests                 | Three existing tests                     |

The existing public structures and functions include:

```rust
Purchase
Sale
ValuationMethod
InventoryOutput
inventory_valuation()
```

The existing valuation methods are:

```rust
pub enum ValuationMethod {
    Fifo,
    Lifo,
    WeightedAverage,
}
```

### 3\. Identified weaknesses

The current implementation is a calculation service rather than a comprehensive operational inventory management engine.

| Finding                                  | Required improvement                                    |
| ---------------------------------------- | ------------------------------------------------------- |
| Monetary values use f64                  | Adopt authoritative exact monetary arithmetic           |
| Quantities use f64                       | Adopt validated quantity representations                |
| Purchase dates are strings               | Use validated temporal representations                  |
| Sales have no transaction dates          | Support chronological movement processing               |
| Sales are aggregated before valuation    | Support transaction-level cost allocation               |
| Purchases are sorted lexicographically   | Establish deterministic chronological ordering          |
| Monetary outputs rounded to two decimals | Apply authoritative currency and precision policies     |
| No explicit rejection of overselling     | Enforce stock availability or authorised deficit policy |
| No currency field                        | Explicit currency semantics                             |
| No product identifier                    | Reference Catalogue identities                          |
| No warehouse or location identifier      | Establish stock location authority                      |
| No batch or serial tracking              | Introduce traceable inventory identities                |
| No movement persistence                  | Introduce durable operational movements                 |
| No reservations                          | Introduce concurrency-safe stock reservations           |
| No accounting commitment references      | Integrate with Accounting through Application           |
| No reporting-framework restrictions      | Enforce applicable valuation standards                  |
| Three calculation tests only             | Expand comprehensive verification                       |

The current FIFO and LIFO algorithms can consume all available inventory without explicitly rejecting an excess sale quantity. The resulting ending quantity can therefore become negative.

The current weighted-average implementation is an aggregate calculation; it does not establish perpetual moving-average valuation.

LIFO must also be restricted to reporting frameworks that permit it. It must not be offered as an IFRS-compliant inventory valuation method.

### 4\. Migration rather than duplication

The recommended architecture is:

Existing Assets inventory valuation

assets/src/inventory.rs

Extract, reconcile and strengthen

Preserve existing contracts and migrate consumers

Inventory domain

Operational quantities, stock movements, cost layers and traceability

Costing

Accounting

Ledger Core

Authoritative financial commitments

Assets shall retain fixed asset registration, depreciation, amortisation, impairment, revaluation, leasing and disposal responsibilities.

Inventory shall become the authoritative operational stock domain.

The final placement of reusable valuation algorithms must be reconciled with existing calculation libraries before implementation. There must not be two independent FIFO, LIFO or weighted-average engines.

### 5\. Additional verified neighbouring components

Further inspection at the same commit confirms:

| Existing component            | Relevant responsibilities                                                                                                 |
| ----------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| domains/assets/               | Fixed assets, biological assets, investment property, intangible assets and inventory valuation                           |
| domains/costing/              | Job costing, product costing, process costing, overhead absorption and apportionment                                      |
| calculations/cost_accounting/ | Activity-based costing, standard costing, material variances, equivalent units, production costs and related calculations |
| kernel/ledger-core/           | Double-entry validation, financial hash chains, reversals and ledger integrity                                            |
| common/                       | Money, currencies, dates, identifiers, hashing and shared financial primitives                                            |

Inventory must reuse these capabilities rather than implement competing versions.

In particular, the existing `calculations/cost_accounting/` crate already declares modules for:

```text
activity_based
actual_cost
budgeted_cost
cost_centre
job_costing
labour_variance
material_variance
overhead_apportionment
standard_cost
target_cost
throughput
total_production_cost
equivalent_units
```

These are not responsibilities to recreate inside Inventory.

### PART II — Institutional purpose

### 6\. Universal inventory management

Vimbai Inventory shall support the following operational contexts:

* Personal and household supplies.

* Retail and wholesale merchandise.

* Raw materials and production components.

* Work in progress and finished goods.

* Agricultural produce and harvested products.

* Food, beverages and perishable goods.

* Pharmaceutical and medical supplies.

* Fuel, energy products and consumables.

* Transportation spare parts and supplies.

* Construction materials.

* Industrial equipment held for sale.

* Government and institutional supplies.

* Humanitarian relief inventory.

* Consigned and customer-owned stock.

* Reusable containers and packaging.

* Commodities and bulk materials.

* Recyclable and recoverable materials.

* Distributed and federated stock networks.

These shall be supported through configurable capabilities, classifications, measurement units and constraints rather than hardcoded industry profiles.

### 7\. Fundamental inventory questions

At any authorised point in time, Vimbai should be able to answer:

| Question                           | Inventory capability                 |
| ---------------------------------- | ------------------------------------ |
| What do I have?                    | Stock identity and balances          |
| Where is it?                       | Location and custody                 |
| Who owns it?                       | Ownership references                 |
| How much is available?             | Availability and reservations        |
| What is its condition?             | Quality and condition                |
| When does it expire?               | Batch and expiry tracking            |
| Where did it come from?            | Provenance and traceability          |
| Where did it go?                   | Movement history                     |
| What did it cost?                  | Cost layers and financial references |
| What is it worth?                  | Authoritative valuation integration  |
| What has been consumed?            | Consumption records                  |
| What is expected to arrive?        | Inbound commitments                  |
| What has been promised?            | Reservations and allocations         |
| What is missing?                   | Reconciliation discrepancies         |
| What needs replenishment?          | Configured replenishment evaluation  |
| Has it been financially processed? | Accounting commitment references     |

### PART III — Architectural boundaries

### 8\. Architectural position

Catalogue

Products · Services · Variants · Commercial prices

### VIMBAI INVENTORY

Stock

Warehouses

Locations

Movements

Reservations

Batches

Serials

Quality

Traceability

Replenishment

Cost layers

Reconciliation

Application orchestration

Procurement

Sales

Transport

Manufacturing

Assets

Costing

Taxation

Invoicing

Documents

Accounting

Recognition · Measurement · Classification

Ledger Core

Authoritative financial commitments

### 9\. Responsibility ownership

| Component         | Authoritative responsibility                                               |
| ----------------- | -------------------------------------------------------------------------- |
| Inventory         | Physical stock quantities, locations, condition, movements and allocations |
| Catalogue         | Product identity, variants, descriptions, commercial offerings and prices  |
| Assets            | Fixed and intangible assets, depreciation and financial asset lifecycle    |
| Procurement       | Supplier sourcing, requisitions and purchase orders                        |
| Sales             | Commercial customer orders                                                 |
| Manufacturing     | Production planning, recipes, bills of materials and production execution  |
| Transport         | Freight movement, carriage, delivery and transportation custody            |
| Costing           | Production cost determination, allocation and cost analysis                |
| Accounting        | Financial recognition and measurement policies                             |
| Ledger Core       | Financial commitments, balances and financial integrity                    |
| Ledger Services   | Ledger-derived information and reconciliation                              |
| Invoicing         | Invoices, credit notes and debit notes                                     |
| Payables          | Supplier financial obligations                                             |
| Receivables       | Customer financial obligations                                             |
| Payments          | Payment observations, not money transfers                                  |
| Taxation          | Applicable tax determination                                               |
| Insurance         | Coverage and claims                                                        |
| Contracts         | Contractual rights and obligations                                         |
| Environmental     | Environmental accounting and sustainability                                |
| Compliance        | Regulatory obligations                                                     |
| Audit             | Independent audit functions                                                |
| Analytics         | General analytical processing                                              |
| Intelligence      | Recommendations and decision assistance                                    |
| Documents         | Document lifecycle, storage and representation                             |
| Multimodal        | OCR, scanning and multimodal extraction                                    |
| Security          | Authoritative security policies and decisions                              |
| Platform Identity | Authentication                                                             |
| Domain Identity   | Economic and legal identity                                                |
| RBAC/ABAC         | Access-control evaluation                                                  |
| Tenancy           | Organisation and Book isolation                                            |
| Books             | Book configuration and lifecycle                                           |
| Runtime           | Execution infrastructure                                                   |
| Database          | Persistence and transactions                                               |
| Offline Sync      | Replication and synchronisation                                            |
| Events            | Event distribution                                                         |
| Notifications     | User communication                                                         |
| Integrations      | External connectivity                                                      |
| Cache             | General caching infrastructure                                             |

Procurement, Sales, Manufacturing, Catalogue, Transport, Books and other proposed components must be reconciled with the wider architecture before being treated as implemented dependencies.

### PART IV — Root crate structure

### 10\. Complete foundation

```text
rust/crates/domains/inventory/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── CHANGELOG.md
├── INVENTORY-DESIGN.md
├── INVENTORY-CONTRACT.md
│
├── src/
├── docs/
├── contracts/
├── specifications/
├── catalog/
├── policies/
├── standards/
├── migrations/
├── locales/
├── fixtures/
├── tests/
├── benches/
└── examples/
```

The proposed source hierarchy below defines logical responsibilities. It does not authorise empty placeholder files or unnecessary abstractions.

### 11\. Cargo requirements

The crate shall:

* Inherit applicable workspace metadata.

* Reuse `vimbai_common::Money`.

* Use approved persistence abstractions.

* Use approved exact quantity representations.

* Prohibit unsafe Rust.

* Remain database-neutral.

* Avoid mandatory external services.

* Avoid circular domain dependencies.

* Support resource-constrained devices.

* Register in the existing Rust workspace.

The final dependency manifest shall be established after consumer and dependency reconciliation.

### PART V — Canonical foundations

### 12\. Foundation modules

```text
src/
├── lib.rs
├── error.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── inventory_scope.rs
│   ├── operational_context.rs
│   ├── quantity_binding.rs
│   ├── measurement_binding.rs
│   ├── monetary_binding.rs
│   ├── temporal_context.rs
│   ├── provenance.rs
│   ├── revision.rs
│   ├── effective_period.rs
│   └── invariants.rs
│
├── contracts/
│   ├── mod.rs
│   ├── commands.rs
│   ├── queries.rs
│   ├── repository.rs
│   ├── movement_contract.rs
│   ├── reservation_contract.rs
│   ├── valuation_contract.rs
│   ├── operation_receipt.rs
│   └── integration_contract.rs
│
└── configuration/
    ├── mod.rs
    ├── configuration_schema.rs
    ├── configuration_revision.rs
    ├── capability_configuration.rs
    ├── stock_policy_binding.rs
    ├── validation.rs
    └── compatibility.rs
```

Common shall own reusable currency, unit, commodity, classification, calendar and monetary primitives where those capabilities are established.

Inventory shall own the application of those primitives to physical stock.

### PART VI — Inventory identity

### 13\. Inventory items

```text
src/items/
├── mod.rs
├── inventory_item.rs
├── item_registry.rs
├── catalogue_reference.rs
├── item_configuration.rs
├── stock_identity.rs
├── stock_classification.rs
├── item_revision.rs
│
├── characteristics/
│   ├── mod.rs
│   ├── storage_requirement.rs
│   ├── handling_requirement.rs
│   ├── tracking_requirement.rs
│   ├── shelf_life_requirement.rs
│   ├── measurement_requirement.rs
│   └── replenishment_requirement.rs
│
└── lifecycle/
    ├── mod.rs
    ├── registration.rs
    ├── activation.rs
    ├── restriction.rs
    ├── suspension.rs
    └── retirement.rs
```

Inventory shall reference the authoritative Catalogue product rather than maintain another product master.

A product may have multiple inventory configurations across locations, Books and organisations.

Services that do not represent physical or otherwise quantifiable stock must not automatically create inventory balances.

### PART VII — Warehouses and locations

### 14\. Warehouse management

```text
src/warehouses/
├── mod.rs
├── warehouse.rs
├── warehouse_registry.rs
├── warehouse_configuration.rs
├── warehouse_capabilities.rs
├── warehouse_availability.rs
├── warehouse_assignment.rs
├── facility_reference.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── registration.rs
│   ├── activation.rs
│   ├── reorganisation.rs
│   ├── suspension.rs
│   └── closure.rs
│
└── operations/
    ├── mod.rs
    ├── receiving_area.rs
    ├── dispatch_area.rs
    ├── storage_area.rs
    ├── staging_area.rs
    ├── quarantine_area.rs
    └── returns_area.rs
```

### 15\. Hierarchical stock locations

```text
src/locations/
├── mod.rs
├── stock_location.rs
├── location_registry.rs
├── location_hierarchy.rs
├── location_revision.rs
├── location_capacity.rs
├── location_availability.rs
│
├── structures/
│   ├── mod.rs
│   ├── zone.rs
│   ├── aisle.rs
│   ├── rack.rs
│   ├── shelf.rs
│   ├── bin.rs
│   └── compartment.rs
│
├── mobile/
│   ├── mod.rs
│   ├── vehicle_stock_location.rs
│   ├── container_stock_location.rs
│   └── temporary_stock_location.rs
│
└── validation/
    ├── mod.rs
    ├── hierarchy_validation.rs
    ├── capacity_validation.rs
    ├── compatibility_validation.rs
    └── location_eligibility.rs
```

The location hierarchy shall support arbitrary authorised nesting.

A household cupboard, shop shelf, warehouse bin, fuel tank, truck or shipping container may be represented as an operational stock location where appropriate.

Financial ownership and valuation of warehouses and vehicles remain with Assets.

### PART VIII — Stock balances

### 16\. Canonical stock positions

```text
src/stock/
├── mod.rs
├── stock_position.rs
├── stock_position_key.rs
├── stock_balance.rs
├── stock_snapshot.rs
├── stock_revision.rs
│
├── dimensions/
│   ├── mod.rs
│   ├── item_dimension.rs
│   ├── location_dimension.rs
│   ├── ownership_dimension.rs
│   ├── custody_dimension.rs
│   ├── batch_dimension.rs
│   ├── serial_dimension.rs
│   ├── condition_dimension.rs
│   └── custom_dimension_binding.rs
│
├── projections/
│   ├── mod.rs
│   ├── on_hand.rs
│   ├── available.rs
│   ├── reserved.rs
│   ├── allocated.rs
│   ├── in_transit.rs
│   ├── quarantined.rs
│   ├── damaged.rs
│   ├── expired.rs
│   ├── expected.rs
│   └── backordered.rs
│
└── validation/
    ├── mod.rs
    ├── quantity_validation.rs
    ├── position_validation.rs
    ├── balance_consistency.rs
    └── stock_verification.rs
```

### Stock availability semantics

| Stock measure | Meaning                                                |
| ------------- | ------------------------------------------------------ |
| On hand       | Physically recorded at a location                      |
| Available     | Eligible for new allocation                            |
| Reserved      | Committed against an authorised demand                 |
| Allocated     | Assigned to a particular fulfilment operation          |
| In transit    | Moving between locations                               |
| Quarantined   | Restricted pending assessment                          |
| Damaged       | Recorded with impaired physical condition              |
| Expected      | Anticipated inbound quantity, not necessarily received |
| Backordered   | Unfulfilled demand                                     |

These measures are not necessarily mutually exclusive. For example, damaged stock may also be quarantined.

Availability shall be calculated using explicitly defined dimensions and eligibility rules to avoid double subtraction.

### PART IX — Inventory movements

### 17\. Authoritative movement records

```text
src/movements/
├── mod.rs
├── movement.rs
├── movement_identity.rs
├── movement_line.rs
├── movement_context.rs
├── movement_source.rs
├── movement_destination.rs
├── movement_receipt.rs
├── movement_registry.rs
│
├── types/
│   ├── mod.rs
│   ├── opening_balance.rs
│   ├── receipt.rs
│   ├── issue.rs
│   ├── transfer.rs
│   ├── consumption.rs
│   ├── production_receipt.rs
│   ├── return_movement.rs
│   ├── adjustment.rs
│   ├── condition_change.rs
│   ├── ownership_change.rs
│   └── disposal.rs
│
├── execution/
│   ├── mod.rs
│   ├── movement_preparation.rs
│   ├── movement_validation.rs
│   ├── movement_commitment.rs
│   ├── movement_confirmation.rs
│   └── movement_reconciliation.rs
│
└── corrections/
    ├── mod.rs
    ├── correction_request.rs
    ├── compensating_movement.rs
    ├── correction_reference.rs
    └── correction_verification.rs
```

Inventory shall maintain durable operational movement history.

This is not a second financial ledger. Movement records establish physical quantities and custody facts, not general-ledger balances or independent debit and credit entries.

Committed stock movements must not be silently edited or deleted. Corrections shall preserve the original movement and its relationship to the authorised correction.

### PART X — Receiving

### 18\. Inbound inventory

```text
src/receiving/
├── mod.rs
├── receiving_request.rs
├── receiving_record.rs
├── expected_receipt.rs
├── purchase_order_reference.rs
├── shipment_reference.rs
├── receipt_line.rs
│
├── execution/
│   ├── mod.rs
│   ├── arrival_confirmation.rs
│   ├── unloading_confirmation.rs
│   ├── quantity_verification.rs
│   ├── identity_verification.rs
│   ├── batch_capture.rs
│   ├── serial_capture.rs
│   ├── condition_capture.rs
│   └── receipt_confirmation.rs
│
├── exceptions/
│   ├── mod.rs
│   ├── short_receipt.rs
│   ├── excess_receipt.rs
│   ├── damaged_receipt.rs
│   ├── incorrect_item.rs
│   ├── rejected_receipt.rs
│   └── unidentified_receipt.rs
│
└── reconciliation/
    ├── mod.rs
    ├── order_receipt_matching.rs
    ├── receipt_discrepancy.rs
    └── receipt_resolution.rs
```

Receipt of goods, acceptance of goods, transfer of ownership and financial recognition shall remain distinct facts.

### PART XI — Putaway and storage

### 19\. Warehouse placement

```text
src/putaway/
├── mod.rs
├── putaway_request.rs
├── putaway_plan.rs
├── location_selection.rs
├── capacity_binding.rs
├── compatibility_binding.rs
├── putaway_assignment.rs
├── putaway_confirmation.rs
└── putaway_exception.rs

src/storage_operations/
├── mod.rs
├── storage_assignment.rs
├── storage_condition.rs
├── storage_compatibility.rs
├── location_occupancy.rs
├── storage_duration.rs
├── environmental_observation.rs
└── storage_restriction.rs
```

Location recommendations may consider capacity, compatibility, accessibility, handling requirements and expiry.

General optimisation algorithms shall be reused from approved shared components.

### PART XII — Reservations and allocations

### 20\. Concurrent stock reservations

```text
src/reservations/
├── mod.rs
├── reservation.rs
├── reservation_registry.rs
├── reservation_request.rs
├── reservation_context.rs
├── reservation_priority.rs
├── reservation_expiry.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── hold.rs
│   ├── confirmation.rs
│   ├── modification.rs
│   ├── partial_release.rs
│   ├── expiration.rs
│   ├── cancellation.rs
│   └── fulfilment.rs
│
└── controls/
    ├── mod.rs
    ├── availability_guard.rs
    ├── concurrent_reservation.rs
    ├── delegated_quantity.rs
    └── reservation_verification.rs

src/allocations/
├── mod.rs
├── allocation.rs
├── allocation_plan.rs
├── reservation_reference.rs
├── batch_allocation.rs
├── serial_allocation.rs
├── location_allocation.rs
├── partial_allocation.rs
├── allocation_release.rs
└── allocation_validation.rs
```

Two concurrent users must not independently reserve the same final available stock quantity.

Reservations shall not automatically reduce physical on-hand stock.

### PART XIII — Picking, packing and dispatch

### 21\. Picking

```text
src/picking/
├── mod.rs
├── pick_request.rs
├── pick_list.rs
├── pick_plan.rs
├── pick_assignment.rs
│
├── strategies/
│   ├── mod.rs
│   ├── single_order.rs
│   ├── batch_picking.rs
│   ├── zone_picking.rs
│   ├── wave_picking.rs
│   └── priority_binding.rs
│
└── execution/
    ├── mod.rs
    ├── item_confirmation.rs
    ├── quantity_confirmation.rs
    ├── batch_confirmation.rs
    ├── serial_confirmation.rs
    ├── short_pick.rs
    └── pick_completion.rs
```

### 22\. Packing

```text
src/packing/
├── mod.rs
├── packing_request.rs
├── packing_plan.rs
├── package.rs
├── package_contents.rs
├── packaging_reference.rs
├── package_measurements.rs
├── package_label_reference.rs
├── packing_verification.rs
└── packing_completion.rs
```

### 23\. Inventory dispatch

```text
src/dispatch/
├── mod.rs
├── dispatch_request.rs
├── dispatch_record.rs
├── dispatch_line.rs
├── shipment_reference.rs
├── carrier_reference.rs
├── loading_confirmation.rs
├── stock_release.rs
├── custody_handover_binding.rs
├── dispatch_confirmation.rs
└── dispatch_reconciliation.rs
```

Inventory dispatch releases stock from its operational location.

Transport owns vehicle dispatch, carriage, transportation routing and delivery execution.

### PART XIV — Stock transfers

### 24\. Internal and distributed transfers

```text
src/transfers/
├── mod.rs
├── transfer.rs
├── transfer_registry.rs
├── transfer_request.rs
├── transfer_plan.rs
├── transfer_line.rs
├── transfer_authority.rs
│
├── types/
│   ├── mod.rs
│   ├── location_transfer.rs
│   ├── warehouse_transfer.rs
│   ├── branch_transfer.rs
│   ├── mobile_stock_transfer.rs
│   └── cross_book_transfer_binding.rs
│
├── execution/
│   ├── mod.rs
│   ├── transfer_reservation.rs
│   ├── source_release.rs
│   ├── transit_confirmation.rs
│   ├── destination_receipt.rs
│   └── transfer_completion.rs
│
└── exceptions/
    ├── mod.rs
    ├── partial_transfer.rs
    ├── missing_transfer.rs
    ├── damaged_transfer.rs
    ├── rejected_transfer.rs
    └── transfer_reconciliation.rs
```

Source stock location

Reserved for transfer

In-transit stock

Destination receipt

Destination stock available

An internal transfer shall conserve total quantity, subject to explicitly recorded losses, transformations or measurement differences.

Cross-organisation transfers must not bypass ownership, contractual or financial boundaries.

### PART XV — Batches and lots

### 25\. Batch traceability

```text
src/batches/
├── mod.rs
├── batch.rs
├── batch_registry.rs
├── batch_identity.rs
├── supplier_batch_reference.rs
├── production_batch_reference.rs
├── batch_quantity.rs
├── batch_condition.rs
├── batch_provenance.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── registration.rs
│   ├── activation.rs
│   ├── restriction.rs
│   ├── exhaustion.rs
│   └── retirement.rs
│
└── genealogy/
    ├── mod.rs
    ├── parent_batch.rs
    ├── child_batch.rs
    ├── batch_split.rs
    ├── batch_merge.rs
    ├── transformation_reference.rs
    └── genealogy_verification.rs
```

Batch splitting and merging must preserve traceable relationships and applicable quantity conservation.

### PART XVI — Serial numbers

### 26\. Individually tracked stock

```text
src/serials/
├── mod.rs
├── serial_identity.rs
├── serial_registry.rs
├── manufacturer_serial_reference.rs
├── serial_assignment.rs
├── serial_location.rs
├── serial_condition.rs
├── serial_ownership_reference.rs
├── serial_movement_history.rs
│
└── validation/
    ├── mod.rs
    ├── uniqueness_scope.rs
    ├── duplicate_serial.rs
    ├── serial_quantity_validation.rs
    └── serial_consistency.rs
```

An individually tracked physical unit must not simultaneously exist at two authoritative stock locations.

Serial uniqueness shall use the appropriate product, manufacturer or globally defined namespace rather than assume all manufacturer serial numbers are globally unique.

### PART XVII — Expiry and shelf life

### 27\. Perishable inventory

```text
src/expiry/
├── mod.rs
├── expiry_date.rs
├── manufacture_date.rs
├── best_before_date.rs
├── use_by_date.rs
├── shelf_life.rs
├── remaining_shelf_life.rs
├── expiry_policy.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── expiry_evaluation.rs
│   ├── shelf_life_eligibility.rs
│   ├── destination_requirement.rs
│   └── expired_stock_restriction.rs
│
└── disposition/
    ├── mod.rs
    ├── expiry_quarantine.rs
    ├── authorised_return.rs
    ├── disposal_binding.rs
    └── expiry_evidence.rs
```

Physical stock rotation shall support FEFO, meaning first-expiring-first-out.

FEFO is a physical stock selection strategy, not a financial valuation method.

Expiry monitoring shall follow the repository's approved alerts and monitoring architecture.

### PART XVIII — Units and measurements

### 28\. Quantity management

```text
src/measurements/
├── mod.rs
├── stock_quantity.rs
├── measurement_context.rs
├── base_unit_reference.rs
├── transaction_unit_reference.rs
├── conversion_reference.rs
├── measurement_precision.rs
│
├── packaging/
│   ├── mod.rs
│   ├── packaging_unit_reference.rs
│   ├── package_quantity.rs
│   └── package_conversion_binding.rs
│
├── variable_measurement/
│   ├── mod.rs
│   ├── catch_weight.rs
│   ├── measured_volume.rs
│   ├── measured_length.rs
│   ├── measurement_uncertainty.rs
│   └── measurement_evidence.rs
│
└── validation/
    ├── mod.rs
    ├── dimension_validation.rs
    ├── conversion_validation.rs
    └── quantity_precision_validation.rs
```

Common Units shall own reusable unit definitions and conversions.

Inventory shall support units, cartons, pallets, kilograms, tonnes, litres, metres, cubic metres and other compatible measurement dimensions without inventing another universal units registry.

### PART XIX — Ownership and custody

### 29\. Stock ownership

```text
src/ownership/
├── mod.rs
├── stock_owner_reference.rs
├── ownership_context.rs
├── ownership_interest.rs
├── ownership_transfer.rs
├── ownership_evidence.rs
│
├── consignment/
│   ├── mod.rs
│   ├── consignment_stock.rs
│   ├── consignor_reference.rs
│   ├── consignee_reference.rs
│   ├── consignment_receipt.rs
│   ├── consignment_consumption.rs
│   └── consignment_return.rs
│
└── third_party/
    ├── mod.rs
    ├── customer_owned_stock.rs
    ├── supplier_owned_stock.rs
    ├── entrusted_stock.rs
    └── ownership_reconciliation.rs
```

### 30\. Inventory custody

```text
src/custody/
├── mod.rs
├── inventory_custody_reference.rs
├── custodian_reference.rs
├── location_custody.rs
├── custody_acceptance.rs
├── custody_release.rs
├── transport_handover_binding.rs
├── custody_discrepancy.rs
└── custody_verification.rs
```

Ownership, physical possession, operational control and financial recognition must remain distinct.

Customer goods held in a warehouse shall not automatically become the warehouse operator's financial assets.

### PART XX — Quality management

### 31\. Inventory quality and condition

```text
src/quality/
├── mod.rs
├── quality_requirement.rs
├── quality_status.rs
├── condition_record.rs
├── quality_evidence.rs
│
├── inspections/
│   ├── mod.rs
│   ├── inspection_request.rs
│   ├── inspection_plan.rs
│   ├── sampling_binding.rs
│   ├── inspection_observation.rs
│   ├── inspection_result.rs
│   └── inspection_confirmation.rs
│
├── quarantine/
│   ├── mod.rs
│   ├── quarantine_record.rs
│   ├── quarantine_reason.rs
│   ├── quarantine_assignment.rs
│   ├── release_request.rs
│   └── release_confirmation.rs
│
├── nonconformance/
│   ├── mod.rs
│   ├── nonconformance_record.rs
│   ├── defect_classification.rs
│   ├── corrective_action_binding.rs
│   └── disposition_reference.rs
│
└── grading/
    ├── mod.rs
    ├── grade_reference.rs
    ├── grading_observation.rs
    ├── grade_assignment.rs
    └── grade_revision.rs
```

Inventory owns stock eligibility and condition. General regulatory certification and enterprise quality-management workflows shall remain with their authoritative components.

### PART XXI — Product recalls

### 32\. Recall operations

```text
src/recalls/
├── mod.rs
├── recall_reference.rs
├── recall_scope.rs
├── affected_item.rs
├── affected_batch.rs
├── affected_serial.rs
├── traceability_binding.rs
├── stock_restriction.rs
├── customer_disclosure_binding.rs
├── return_coordination.rs
├── recall_reconciliation.rs
└── recall_completion.rs
```

A recall shall identify affected stock through batch, serial and movement relationships.

Mandatory recall restrictions must prevent prohibited fulfilment.

### PART XXII — Returns and reverse inventory

### 33\. Returns management

```text
src/returns/
├── mod.rs
├── return_request.rs
├── return_authorisation_reference.rs
├── original_movement_reference.rs
├── return_receipt.rs
│
├── customer_returns/
│   ├── mod.rs
│   ├── returned_item.rs
│   ├── condition_assessment.rs
│   ├── restock_eligibility.rs
│   └── return_completion.rs
│
├── supplier_returns/
│   ├── mod.rs
│   ├── supplier_return_request.rs
│   ├── return_dispatch.rs
│   ├── supplier_acceptance.rs
│   └── supplier_return_reconciliation.rs
│
└── disposition/
    ├── mod.rs
    ├── restock.rs
    ├── quarantine.rs
    ├── refurbishment_binding.rs
    ├── recycling_binding.rs
    └── disposal_binding.rs
```

Returning a physical item must not automatically initiate a refund or financial reversal.

Application shall coordinate the applicable Invoicing, Receivables, Payables, Accounting and payment-observation operations.

### PART XXIII — Consumption and issues

### 34\. Internal stock consumption

```text
src/consumption/
├── mod.rs
├── consumption_request.rs
├── consumption_record.rs
├── consumption_context.rs
├── stock_issue_reference.rs
├── cost_object_reference.rs
│
├── contexts/
│   ├── mod.rs
│   ├── personal_consumption.rs
│   ├── operational_consumption.rs
│   ├── production_consumption.rs
│   ├── maintenance_consumption.rs
│   ├── transport_consumption.rs
│   └── institutional_consumption.rs
│
└── reconciliation/
    ├── mod.rs
    ├── issued_vs_consumed.rs
    ├── unused_material_return.rs
    ├── consumption_difference.rs
    └── consumption_verification.rs
```

This supports fuel consumption, spare parts, household supplies, medical consumables, office supplies and production materials using the same foundations.

### PART XXIV — Manufacturing integration

### 35\. Production-related stock

```text
src/production_stock/
├── mod.rs
├── production_order_reference.rs
├── material_requirement_reference.rs
├── bill_of_materials_reference.rs
│
├── materials/
│   ├── mod.rs
│   ├── material_reservation.rs
│   ├── material_issue.rs
│   ├── material_return.rs
│   └── material_consumption.rs
│
├── work_in_progress/
│   ├── mod.rs
│   ├── wip_stock_position.rs
│   ├── wip_movement.rs
│   ├── production_stage_reference.rs
│   └── wip_quantity_reconciliation.rs
│
└── outputs/
    ├── mod.rs
    ├── finished_goods_receipt.rs
    ├── joint_product_receipt.rs
    ├── byproduct_receipt.rs
    ├── scrap_receipt.rs
    └── production_output_reconciliation.rs
```

Manufacturing owns production execution, recipes and bills of materials.

Costing owns labour, overhead and production cost allocation.

Inventory owns the physical material issues, returns and production outputs.

### PART XXV — Kits, bundles and packaging

### 36\. Physical stock composition

```text
src/composition/
├── mod.rs
├── composition_reference.rs
├── component_quantity.rs
├── assembly_instruction_reference.rs
│
├── kitting/
│   ├── mod.rs
│   ├── kit_reservation.rs
│   ├── component_issue.rs
│   ├── kit_receipt.rs
│   └── kit_reconciliation.rs
│
├── disassembly/
│   ├── mod.rs
│   ├── disassembly_request.rs
│   ├── component_recovery.rs
│   └── disassembly_reconciliation.rs
│
└── repackaging/
    ├── mod.rs
    ├── repackaging_request.rs
    ├── source_quantity.rs
    ├── resulting_quantity.rs
    └── repackaging_verification.rs
```

A commercial bundle that merely groups separately sold products must not be confused with a physical assembled stock item.

Catalogue owns commercial bundle definitions. Manufacturing owns production definitions.

### PART XXVI — Containers and reusable packaging

### 37\. Containerised stock

```text
src/containers/
├── mod.rs
├── container_reference.rs
├── container_identity.rs
├── container_contents.rs
├── container_location.rs
├── container_capacity.rs
├── seal_reference.rs
├── container_assignment.rs
├── container_release.rs
│
└── reusable/
    ├── mod.rs
    ├── reusable_packaging_reference.rs
    ├── packaging_issue.rs
    ├── packaging_return.rs
    ├── packaging_condition.rs
    └── packaging_reconciliation.rs
```

This supports pallets, crates, bottles, cylinders, drums, bins and other reusable packaging.

Container movement during transportation shall integrate with Transport rather than reproduce its shipment system.

### PART XXVII — Stock counting

### 38\. Physical inventory verification

```text
src/counting/
├── mod.rs
├── count_session.rs
├── count_scope.rs
├── count_plan.rs
├── count_assignment.rs
├── count_snapshot.rs
│
├── methods/
│   ├── mod.rs
│   ├── full_count.rs
│   ├── cycle_count.rs
│   ├── spot_count.rs
│   ├── blind_count.rs
│   └── recount.rs
│
├── execution/
│   ├── mod.rs
│   ├── count_observation.rs
│   ├── quantity_capture.rs
│   ├── batch_capture.rs
│   ├── serial_capture.rs
│   ├── movement_during_count.rs
│   └── count_confirmation.rs
│
└── reconciliation/
    ├── mod.rs
    ├── expected_quantity.rs
    ├── observed_quantity.rs
    ├── count_difference.rs
    ├── recount_requirement.rs
    └── adjustment_request.rs
```

Stock counting shall support ongoing business operations through a consistent snapshot and movement reconciliation.

A physical count shall not silently overwrite the system's authoritative stock quantity.

### PART XXVIII — Adjustments and losses

### 39\. Stock corrections

```text
src/adjustments/
├── mod.rs
├── adjustment_request.rs
├── adjustment_reason.rs
├── adjustment_evidence.rs
├── approval_binding.rs
├── adjustment_commitment.rs
├── adjustment_receipt.rs
└── adjustment_verification.rs

src/losses/
├── mod.rs
├── loss_record.rs
├── shrinkage_observation.rs
├── spoilage_record.rs
├── breakage_record.rs
├── missing_stock.rs
├── suspected_theft_evidence.rs
├── measurement_difference.rs
├── insurance_claim_binding.rs
└── loss_reconciliation.rs
```

A discrepancy shall not automatically be classified as theft, employee liability or fraud.

Financial recognition shall follow the applicable Accounting policies.

### PART XXIX — Disposal and recovery

### 40\. End-of-life stock operations

```text
src/disposition/
├── mod.rs
├── disposition_request.rs
├── disposition_reason.rs
├── disposition_authority.rs
│
├── disposal/
│   ├── mod.rs
│   ├── disposal_plan.rs
│   ├── disposal_execution.rs
│   ├── destruction_evidence.rs
│   └── disposal_confirmation.rs
│
├── recovery/
│   ├── mod.rs
│   ├── salvage_reference.rs
│   ├── recoverable_material.rs
│   ├── recovered_quantity.rs
│   └── recovery_receipt.rs
│
└── recycling/
    ├── mod.rs
    ├── recycling_reference.rs
    ├── material_release.rs
    ├── recycling_confirmation.rs
    └── environmental_binding.rs
```

Fixed asset disposal remains with Assets. Inventory disposal concerns stock held under Inventory authority.

### PART XXX — Replenishment

### 41\. Inventory supply planning

```text
src/replenishment/
├── mod.rs
├── replenishment_requirement.rs
├── replenishment_policy.rs
├── replenishment_context.rs
├── supply_source_reference.rs
│
├── strategies/
│   ├── mod.rs
│   ├── reorder_point.rs
│   ├── minimum_maximum.rs
│   ├── periodic_review.rs
│   ├── demand_driven.rs
│   ├── kanban_binding.rs
│   └── economic_order_quantity_binding.rs
│
├── planning/
│   ├── mod.rs
│   ├── safety_stock_binding.rs
│   ├── lead_time_reference.rs
│   ├── projected_availability.rs
│   ├── net_requirement.rs
│   ├── replenishment_proposal.rs
│   └── supply_allocation.rs
│
└── execution/
    ├── mod.rs
    ├── procurement_request_binding.rs
    ├── transfer_request_binding.rs
    ├── production_request_binding.rs
    └── replenishment_reconciliation.rs
```

Replenishment policies shall be configurable and explicitly authorised.

General forecasting, statistical calculations and optimisation shall be reused from their respective components.

Inventory shall not independently create binding purchase orders or financial commitments merely because a stock threshold has been reached.

### PART XXXI — Inventory planning

### 42\. Demand and supply visibility

```text
src/planning/
├── mod.rs
├── inventory_plan.rs
├── planning_context.rs
├── planning_horizon.rs
│
├── demand/
│   ├── mod.rs
│   ├── demand_reference.rs
│   ├── committed_demand.rs
│   ├── forecast_demand_binding.rs
│   └── demand_reconciliation.rs
│
├── supply/
│   ├── mod.rs
│   ├── expected_supply.rs
│   ├── confirmed_supply.rs
│   ├── purchase_order_binding.rs
│   ├── production_order_binding.rs
│   └── transfer_order_binding.rs
│
└── availability/
    ├── mod.rs
    ├── projected_stock.rs
    ├── available_to_promise.rs
    ├── supply_commitment.rs
    ├── shortage_projection.rs
    └── planning_verification.rs
```

Expected supply must remain distinguishable from physically received and financially recognised inventory.

### PART XXXII — Inventory valuation

### 43\. Authoritative inventory valuation architecture

The existing Assets inventory valuation implementation shall be reconciled with the new Inventory domain and existing calculation libraries.

```text
src/valuation/
├── mod.rs
├── valuation_context.rs
├── valuation_policy_reference.rs
├── valuation_method_binding.rs
├── valuation_snapshot.rs
├── valuation_revision.rs
├── valuation_receipt.rs
│
├── methods/
│   ├── mod.rs
│   ├── fifo_binding.rs
│   ├── lifo_binding.rs
│   ├── weighted_average_binding.rs
│   ├── moving_average_binding.rs
│   ├── specific_identification_binding.rs
│   ├── standard_cost_binding.rs
│   └── retail_method_binding.rs
│
├── cost_basis/
│   ├── mod.rs
│   ├── acquisition_cost.rs
│   ├── conversion_cost_reference.rs
│   ├── landed_cost_reference.rs
│   ├── attributable_cost_reference.rs
│   ├── opening_cost_basis.rs
│   └── cost_basis_revision.rs
│
├── adjustments/
│   ├── mod.rs
│   ├── valuation_adjustment.rs
│   ├── retrospective_cost_adjustment.rs
│   ├── provisional_cost_resolution.rs
│   └── adjustment_evidence.rs
│
└── verification/
    ├── mod.rs
    ├── quantity_value_consistency.rs
    ├── method_eligibility.rs
    ├── valuation_reconciliation.rs
    └── valuation_verification.rs
```

### Supported valuation capabilities

| Method                  | Application                                       |
| ----------------------- | ------------------------------------------------- |
| FIFO                    | Earliest eligible cost layers consumed first      |
| Weighted average        | Average cost under the applicable periodic policy |
| Moving weighted average | Recalculation after eligible receipts             |
| Specific identification | Individually attributable inventory costs         |
| LIFO                    | Only where the applicable framework permits       |
| Standard cost           | Approved approximation and variance treatment     |
| Retail method           | Approved estimation technique                     |
| Net realisable value    | Applicable subsequent measurement assessment      |

The authoritative Accounting and Standards components shall determine which methods are permissible.

Inventory shall not independently define accounting standards.

### PART XXXIII — Cost layers

### 44\. Transaction-level cost traceability

```text
src/cost_layers/
├── mod.rs
├── cost_layer.rs
├── cost_layer_identity.rs
├── cost_layer_registry.rs
├── cost_layer_source.rs
├── cost_layer_quantity.rs
├── cost_layer_amount.rs
├── cost_layer_currency.rs
├── cost_layer_revision.rs
│
├── allocation/
│   ├── mod.rs
│   ├── cost_allocation.rs
│   ├── layer_selection_binding.rs
│   ├── partial_consumption.rs
│   ├── full_consumption.rs
│   ├── allocation_receipt.rs
│   └── allocation_validation.rs
│
├── restoration/
│   ├── mod.rs
│   ├── returned_cost_reference.rs
│   ├── restored_quantity.rs
│   ├── restored_cost.rs
│   └── restoration_verification.rs
│
└── reconciliation/
    ├── mod.rs
    ├── remaining_layer_quantity.rs
    ├── remaining_layer_value.rs
    ├── consumed_layer_value.rs
    ├── rounding_residual_binding.rs
    └── layer_verification.rs
```

Each eligible stock receipt shall establish or reference its applicable cost basis.

Each financially relevant stock issue shall retain the cost allocation evidence required by Accounting.

Cost layers shall not constitute an independent financial ledger.

### 45\. Illustrative FIFO operation

An organisation purchases:

* 100 units at $10 each.

* 100 units at $12 each.

It subsequently sells 150 units.

### FIFO cost allocation

Original inventory: 200 units costing $2,200

100 × $10

100 × $12

Allocation after selling 150 units

100 sold

50 sold

50 left

Cost of goods sold

### $1,600

Remaining inventory

### $600

Inventory shall preserve which cost layers were consumed, their quantities, their original costs and the applicable valuation policy revision.

### PART XXXIV — Landed costs

### 46\. Acquisition-related cost evidence

```text
src/landed_cost/
├── mod.rs
├── landed_cost_context.rs
├── acquisition_reference.rs
├── shipment_reference.rs
├── attributable_cost_reference.rs
│
├── components/
│   ├── mod.rs
│   ├── purchase_cost_reference.rs
│   ├── freight_cost_reference.rs
│   ├── customs_duty_reference.rs
│   ├── insurance_cost_reference.rs
│   ├── handling_cost_reference.rs
│   └── nonrecoverable_tax_reference.rs
│
├── allocation/
│   ├── mod.rs
│   ├── allocation_basis_binding.rs
│   ├── quantity_basis.rs
│   ├── weight_basis.rs
│   ├── volume_basis.rs
│   ├── value_basis.rs
│   └── allocation_result_reference.rs
│
└── reconciliation/
    ├── mod.rs
    ├── estimated_cost_reference.rs
    ├── actual_cost_reference.rs
    ├── cost_difference.rs
    └── cost_adjustment_binding.rs
```

Costing shall perform the authoritative allocation calculations.

Accounting shall determine whether a cost qualifies for inventory recognition.

Inventory shall associate the approved allocation with the appropriate stock and cost layers.

### PART XXXV — Net realisable value

### 47\. Subsequent inventory measurement

```text
src/subsequent_measurement/
├── mod.rs
├── measurement_context.rs
├── carrying_amount_reference.rs
├── valuation_evidence.rs
│
├── net_realisable_value/
│   ├── mod.rs
│   ├── estimated_selling_price_reference.rs
│   ├── completion_cost_reference.rs
│   ├── selling_cost_reference.rs
│   ├── nrv_calculation_binding.rs
│   └── nrv_assessment_reference.rs
│
├── write_down/
│   ├── mod.rs
│   ├── write_down_indicator.rs
│   ├── write_down_request.rs
│   ├── measurement_result_reference.rs
│   └── recognition_receipt_reference.rs
│
└── reversal/
    ├── mod.rs
    ├── recovery_indicator.rs
    ├── reversal_eligibility_binding.rs
    ├── reversal_request.rs
    └── reversal_receipt_reference.rs
```

The existing Assets module documentation mentions net realisable value functionality. Its actual implementation location and consumers must be traced before assigning the final reusable calculation owner.

Inventory supplies stock-specific facts. Accounting determines financial measurement and recognition.

### PART XXXVI — Continuous accounting

### 48\. End-to-end financial processing

Inventory shall integrate with Vimbai's continuous accounting architecture.

* Inventory operation entered, scanned or imported

* Operational facts and authority validated

* Stock movement committed under the applicable transaction contract

* Cost basis and allocation evidence established

* Application coordinates applicable financial domains

* Accounting determines financial recognition

* Ledger Core commits the authorised financial transaction

* Inventory links the authoritative commitment receipt

* Financial and operational reports become available

Users shall not have to wait until the end of a month or financial year to view inventory valuation, cost of goods sold, gross profit or financial statements.

Financial information shall identify its committed checkpoint and any outstanding recognition operations.

### 49\. Illustrative financial effects

| Inventory operation         | Possible financial consequence                        |
| --------------------------- | ----------------------------------------------------- |
| Purchase receipt            | Inventory recognition and supplier obligation         |
| Sale fulfilment             | Inventory derecognition and cost of goods sold        |
| Production material issue   | Transfer into work in progress                        |
| Production completion       | Transfer into finished goods                          |
| Internal warehouse transfer | Normally no change in total inventory carrying amount |
| Customer return             | Applicable inventory restoration                      |
| Supplier return             | Inventory derecognition and supplier adjustment       |
| Stock loss                  | Applicable expense or loss recognition                |
| Inventory write-down        | Reduction in carrying amount                          |
| Consignment receipt         | Possibly no asset recognition                         |
| Personal consumption        | Applicable withdrawal or consumption recognition      |
| Donation distribution       | Applicable non-exchange expense recognition           |

These are illustrative outcomes, not hardcoded posting templates.

Accounting must determine the correct treatment from the economic substance, applicable framework, ownership, control and authorised policy.

### 50\. Financial consistency

```text
src/financial_integration/
├── mod.rs
├── economic_event_fact.rs
├── recognition_context.rs
├── recognition_request_reference.rs
├── recognition_status.rs
├── financial_commitment_reference.rs
├── financial_checkpoint_reference.rs
├── pending_recognition.rs
├── failed_recognition.rs
├── recognition_reconciliation.rs
└── financial_consistency_verification.rs
```

A failed financial posting must not erase the fact that goods were physically received, consumed or delivered.

Where a shared atomic transaction is supported, the relevant operational and financial commitments shall be coordinated accordingly.

Where atomic commitment across components is unavailable, durable intent, idempotency, explicit pending states and reconciliation shall be required.

### PART XXXVII — Inventory reconciliation

### 51\. Operational reconciliation

```text
src/reconciliation/
├── mod.rs
├── reconciliation_context.rs
├── reconciliation_period.rs
├── reconciliation_snapshot.rs
├── reconciliation_receipt.rs
│
├── physical/
│   ├── mod.rs
│   ├── physical_vs_recorded.rs
│   ├── location_reconciliation.rs
│   ├── batch_reconciliation.rs
│   ├── serial_reconciliation.rs
│   └── custody_reconciliation.rs
│
├── movements/
│   ├── mod.rs
│   ├── receipt_reconciliation.rs
│   ├── issue_reconciliation.rs
│   ├── transfer_reconciliation.rs
│   ├── consumption_reconciliation.rs
│   └── production_reconciliation.rs
│
├── valuation/
│   ├── mod.rs
│   ├── cost_layer_reconciliation.rs
│   ├── quantity_value_reconciliation.rs
│   ├── provisional_cost_reconciliation.rs
│   └── financial_balance_binding.rs
│
└── outcomes/
    ├── mod.rs
    ├── discrepancy.rs
    ├── unresolved_difference.rs
    ├── resolution_reference.rs
    └── reconciliation_verification.rs
```

Inventory reconciliation shall identify differences between physical stock, operational records, cost layers and authorised financial references.

Ledger Services and Accounting shall remain responsible for authoritative financial reconciliation.

### PART XXXVIII — Procurement integration

### 52\. Procure-to-stock lifecycle

```text
src/integration/procurement/
├── mod.rs
├── purchase_requisition_binding.rs
├── request_for_quotation_reference.rs
├── supplier_quotation_reference.rs
├── purchase_order_reference.rs
├── expected_receipt_binding.rs
├── goods_received_fact.rs
├── purchase_return_fact.rs
├── matching_evidence.rs
└── procurement_reconciliation.rs
```

The complete operational chain shall support:

```text
Purchase requisition
    → Request for quotation
    → Supplier quotation
    → Purchase order
    → Expected receipt
    → Goods received note
    → Inspection and acceptance
    → Stock commitment
    → Supplier invoice matching
    → Financial recognition
    → Settlement observation
    → Reconciliation
```

Inventory supplies goods-received evidence for two-way, three-way or inspection-inclusive matching.

The general procurement matching engine shall not be duplicated inside Inventory.

### PART XXXIX — Sales integration

### 53\. Order-to-fulfilment lifecycle

```text
src/integration/sales/
├── mod.rs
├── quotation_reference.rs
├── sales_order_reference.rs
├── availability_fact.rs
├── reservation_binding.rs
├── fulfilment_requirement.rs
├── picking_binding.rs
├── dispatch_fact.rs
├── delivery_reference.rs
├── return_fact.rs
└── sales_reconciliation.rs
```

A sales order may create an authorised reservation without immediately reducing on-hand inventory.

Physical stock release and financial revenue recognition must follow their respective authoritative policies.

### PART XL — Transport integration

### 54\. Transportation stock operations

```text
src/integration/transport/
├── mod.rs
├── shipment_reference.rs
├── vehicle_reference.rs
├── vehicle_stock_location.rs
├── freight_manifest_reference.rs
├── loading_fact.rs
├── unloading_fact.rs
├── custody_handover_binding.rs
├── proof_of_delivery_reference.rs
├── fuel_issue_fact.rs
├── spare_part_issue_fact.rs
├── transit_loss_fact.rs
└── transport_reconciliation.rs
```

This shall support the comprehensive Transport design discussed previously.

A kombi operator may use Inventory for:

* Fuel stocks.

* Engine oil and lubricants.

* Tyres and spare parts.

* Maintenance consumables.

* Cleaning supplies.

* Ticket rolls and packaging.

* Stock carried in vehicles.

* Fuel and spare-part issues to individual vehicles.

Transport shall record the operational consumption of those resources. Inventory shall record their physical stock movements. Costing shall determine applicable vehicle and trip costs.

### PART XLI — Other cross-domain integrations

### 55\. Consolidated integration architecture

```text
src/integration/
├── mod.rs
├── integration_context.rs
├── external_reference.rs
├── integration_receipt.rs
│
├── catalogue/
│   ├── mod.rs
│   ├── product_reference.rs
│   ├── variant_reference.rs
│   ├── classification_reference.rs
│   ├── packaging_reference.rs
│   └── product_revision_binding.rs
│
├── assets/
│   ├── mod.rs
│   ├── asset_reference.rs
│   ├── warehouse_asset_reference.rs
│   ├── equipment_reference.rs
│   └── inventory_asset_conversion_binding.rs
│
├── costing/
│   ├── mod.rs
│   ├── cost_object_reference.rs
│   ├── material_cost_fact.rs
│   ├── production_cost_reference.rs
│   ├── landed_cost_reference.rs
│   └── variance_input.rs
│
├── manufacturing/
│   ├── mod.rs
│   ├── production_order_reference.rs
│   ├── material_requirement_reference.rs
│   ├── material_issue_fact.rs
│   ├── production_output_fact.rs
│   └── manufacturing_reconciliation.rs
│
├── invoicing/
│   ├── mod.rs
│   ├── invoice_reference.rs
│   ├── invoice_line_reference.rs
│   ├── fulfilled_quantity_fact.rs
│   └── credit_note_reference.rs
│
├── payables/
│   ├── mod.rs
│   ├── supplier_obligation_reference.rs
│   ├── receipt_evidence.rs
│   └── supplier_return_evidence.rs
│
├── receivables/
│   ├── mod.rs
│   ├── customer_obligation_reference.rs
│   ├── fulfilment_evidence.rs
│   └── customer_return_evidence.rs
│
├── taxation/
│   ├── mod.rs
│   ├── tax_classification_reference.rs
│   ├── jurisdiction_reference.rs
│   ├── taxable_activity_fact.rs
│   └── tax_result_reference.rs
│
├── insurance/
│   ├── mod.rs
│   ├── coverage_reference.rs
│   ├── insured_stock_reference.rs
│   ├── stock_loss_evidence.rs
│   └── claim_reference.rs
│
├── environmental/
│   ├── mod.rs
│   ├── material_consumption_fact.rs
│   ├── waste_quantity_fact.rs
│   ├── recycled_quantity_fact.rs
│   └── environmental_evidence.rs
│
├── compliance/
│   ├── mod.rs
│   ├── regulated_item_reference.rs
│   ├── storage_requirement_reference.rs
│   ├── permit_reference.rs
│   ├── inspection_requirement_reference.rs
│   └── compliance_evidence.rs
│
├── contracts/
│   ├── mod.rs
│   ├── supply_agreement_reference.rs
│   ├── consignment_agreement_reference.rs
│   ├── storage_agreement_reference.rs
│   └── contractual_fulfilment_fact.rs
│
└── documents/
    ├── mod.rs
    ├── document_reference.rs
    ├── document_type_binding.rs
    ├── inventory_document_context.rs
    ├── extraction_binding.rs
    └── document_evidence.rs
```

These modules define Inventory-side contracts and references. Application shall coordinate the actual cross-domain execution.

### PART XLII — Traceability and provenance

### 56\. End-to-end stock traceability

```text
src/traceability/
├── mod.rs
├── traceability_context.rs
├── traceability_reference.rs
├── provenance_record.rs
├── movement_lineage.rs
├── ownership_lineage.rs
├── batch_lineage.rs
├── serial_lineage.rs
│
├── backward/
│   ├── mod.rs
│   ├── source_receipt.rs
│   ├── supplier_reference.rs
│   ├── production_origin.rs
│   └── origin_verification.rs
│
├── forward/
│   ├── mod.rs
│   ├── destination_reference.rs
│   ├── customer_reference.rs
│   ├── consumption_reference.rs
│   └── destination_verification.rs
│
└── verification/
    ├── mod.rs
    ├── lineage_completeness.rs
    ├── missing_relationship.rs
    ├── conflicting_relationship.rs
    └── traceability_verification.rs
```

Supplier and source evidence

Receipt · Batch · Serial

Storage and stock movements

Production

Sale

Consumption

Destination and fulfilment evidence

Traceability shall support both backward and forward investigation without exposing unauthorised commercial information.

### PART XLIII — Barcodes, QR codes and identification

### 57\. Physical identification bindings

```text
src/identification/
├── mod.rs
├── identification_reference.rs
├── item_identifier_binding.rs
├── batch_identifier_binding.rs
├── serial_identifier_binding.rs
├── location_identifier_binding.rs
│
├── barcodes/
│   ├── mod.rs
│   ├── barcode_reference.rs
│   ├── barcode_resolution.rs
│   └── barcode_validation.rs
│
├── qr/
│   ├── mod.rs
│   ├── qr_reference.rs
│   ├── qr_resolution.rs
│   └── verification_binding.rs
│
├── rfid/
│   ├── mod.rs
│   ├── tag_reference.rs
│   ├── tag_assignment.rs
│   ├── tag_observation.rs
│   └── tag_reconciliation.rs
│
└── labels/
    ├── mod.rs
    ├── stock_label_context.rs
    ├── label_template_reference.rs
    └── label_document_binding.rs
```

Catalogue shall own product identifiers where appropriate.

Multimodal and Integrations shall own scanning, hardware communication and extraction.

Documents shall own label rendering and printing representations.

### PART XLIV — Sensors and automated observations

### 58\. Inventory telemetry

```text
src/observations/
├── mod.rs
├── inventory_observation.rs
├── observation_source_reference.rs
├── observation_timestamp.rs
├── observation_quality.rs
│
├── measurements/
│   ├── mod.rs
│   ├── weight_observation.rs
│   ├── volume_observation.rs
│   ├── temperature_observation.rs
│   ├── humidity_observation.rs
│   ├── tank_level_observation.rs
│   └── occupancy_observation.rs
│
├── processing/
│   ├── mod.rs
│   ├── observation_validation.rs
│   ├── duplicate_observation.rs
│   ├── out_of_order_observation.rs
│   ├── missing_observation.rs
│   └── stock_fact_derivation.rs
│
└── bindings/
    ├── mod.rs
    ├── sensor_provider_reference.rs
    ├── device_provider_reference.rs
    ├── streaming_binding.rs
    └── integration_binding.rs
```

A sensor observation is not automatically an authoritative stock adjustment.

Observations must retain their source, freshness, measurement uncertainty and verification status.

### PART XLV — Cold chain and regulated inventory

### 59\. Specialised storage constraints

```text
src/storage_constraints/
├── mod.rs
├── storage_constraint.rs
├── constraint_reference.rs
├── compatibility_requirement.rs
│
├── cold_chain/
│   ├── mod.rs
│   ├── temperature_requirement.rs
│   ├── temperature_history.rs
│   ├── excursion_record.rs
│   ├── condition_assessment.rs
│   └── release_eligibility.rs
│
├── regulated_stock/
│   ├── mod.rs
│   ├── classification_binding.rs
│   ├── handling_requirement.rs
│   ├── segregation_requirement.rs
│   ├── access_requirement.rs
│   └── regulatory_evidence.rs
│
└── compatibility/
    ├── mod.rs
    ├── item_compatibility.rs
    ├── location_compatibility.rs
    ├── packaging_compatibility.rs
    └── constraint_validation.rs
```

This shall support pharmaceuticals, food, chemicals, agricultural products and other regulated goods through authorised configuration.

Compliance remains authoritative for legal requirements.

### PART XLVI — Agricultural and commodity inventory

### 60\. Commodity stock integration

```text
src/commodity_stock/
├── mod.rs
├── commodity_reference.rs
├── grade_reference.rs
├── bulk_quantity.rs
├── moisture_observation.rs
├── purity_observation.rs
├── measurement_adjustment_binding.rs
├── storage_condition_binding.rs
├── commodity_batch_reference.rs
└── commodity_reconciliation.rs

src/agricultural_stock/
├── mod.rs
├── biological_asset_reference.rs
├── harvest_reference.rs
├── harvested_produce_receipt.rs
├── grading_binding.rs
├── processing_reference.rs
├── storage_loss.rs
└── agricultural_stock_reconciliation.rs
```

The existing Assets crate already contains biological asset functionality.

Inventory shall not duplicate biological asset valuation or agricultural accounting.

It shall manage eligible harvested products and operational stock after the appropriate recognition boundary.

### PART XLVII — Inventory performance

### 61\. Operational metrics

```text
src/performance/
├── mod.rs
├── metric_definition.rs
├── stock_availability.rs
├── stock_accuracy.rs
├── inventory_age.rs
├── stockout_frequency.rs
├── order_fill_rate.rs
├── reservation_fulfilment.rs
├── picking_accuracy.rs
├── receiving_accuracy.rs
├── warehouse_utilisation.rs
├── storage_duration.rs
├── shrinkage_rate.rs
├── expiry_exposure.rs
├── damaged_stock_ratio.rs
├── inventory_turnover_binding.rs
├── days_inventory_binding.rs
├── gross_margin_binding.rs
└── operational_snapshot.rs
```

Inventory shall own operational metric definitions and their source facts.

General statistical calculations, financial ratios and profitability analysis shall remain with the existing calculation libraries, Analytics, Costing and Reporting.

### PART XLVIII — Vimbai Intelligence

### 62\. Intelligent inventory assistance

```text
src/intelligence/
├── mod.rs
├── recommendation_context.rs
├── recommendation_reference.rs
├── recommendation_validation.rs
│
├── forecasting/
│   ├── mod.rs
│   ├── demand_forecast_binding.rs
│   ├── supply_forecast_binding.rs
│   ├── stockout_forecast_binding.rs
│   └── expiry_forecast_binding.rs
│
├── optimisation/
│   ├── mod.rs
│   ├── replenishment_recommendation.rs
│   ├── warehouse_placement_recommendation.rs
│   ├── transfer_recommendation.rs
│   ├── stock_rotation_recommendation.rs
│   └── allocation_recommendation.rs
│
└── simulation/
    ├── mod.rs
    ├── inventory_scenario.rs
    ├── demand_scenario.rs
    ├── supply_disruption_scenario.rs
    ├── simulation_binding.rs
    └── scenario_result_reference.rs
```

Vimbai Intelligence may assist users with identifying excess inventory, potential shortages, slow-moving stock, inconsistent quantities and replenishment opportunities.

Inventory must remain fully functional without AI.

Automated recommendations and monitoring must comply with the repository's architectural decisions, including restrictions on unsolicited watchpoints and hardcoded thresholds.

### PART XLIX — Comprehensive inventory documents

### 63\. Document ownership

All inventory-related documents shall integrate with the existing:

```text
rust/crates/platform/documents/
```

Inventory owns the operational facts represented by its documents.

Documents owns their storage, schemas, templates, revisions, rendering, signing, distribution, verification, retention and archival.

Multimodal owns OCR+, image interpretation and extraction.

### 64\. Procurement documents

| Document                    | Authoritative owner     |
| --------------------------- | ----------------------- |
| Purchase requisition        | Procurement             |
| Request for quotation       | Procurement             |
| Supplier quotation          | Procurement/Commercial  |
| Quotation comparison        | Procurement             |
| Purchase order              | Procurement             |
| Purchase agreement          | Contracts               |
| Supplier delivery note      | External supplier       |
| Advance shipping notice     | Supplier/Transport      |
| Expected goods receipt      | Inventory               |
| Goods received note (GRN)   | Inventory               |
| Material receipt note       | Inventory               |
| Receiving inspection report | Inventory               |
| Goods rejection note        | Inventory               |
| Short delivery report       | Inventory               |
| Excess delivery report      | Inventory               |
| Purchase return note        | Inventory/Procurement   |
| Supplier invoice            | Invoicing/Payables      |
| Three-way matching evidence | Application/Procurement |

### 65\. Warehouse and stock documents

| Document                     | Operational owner |
| ---------------------------- | ----------------- |
| Inventory register           | Inventory         |
| Stock register               | Inventory         |
| Stock card                   | Inventory         |
| Bin card                     | Inventory         |
| Warehouse register           | Inventory         |
| Location register            | Inventory         |
| Warehouse location map       | Inventory         |
| Stock movement record        | Inventory         |
| Stock balance statement      | Inventory         |
| Stock availability statement | Inventory         |
| Putaway instruction          | Inventory         |
| Putaway confirmation         | Inventory         |
| Storage assignment           | Inventory         |
| Warehouse occupancy report   | Inventory         |
| Stock ageing report          | Inventory         |
| Inventory position statement | Inventory         |

### 66\. Stock transfer documents

| Document                          | Operational owner |
| --------------------------------- | ----------------- |
| Stock transfer requisition        | Inventory         |
| Stock transfer order              | Inventory         |
| Stock transfer note               | Inventory         |
| Inter-warehouse transfer note     | Inventory         |
| Inter-branch transfer note        | Inventory         |
| Transfer dispatch note            | Inventory         |
| Transfer receipt note             | Inventory         |
| In-transit stock statement        | Inventory         |
| Transfer discrepancy report       | Inventory         |
| Transfer reconciliation statement | Inventory         |

### 67\. Sales and fulfilment documents

| Document                       | Authoritative owner                       |
| ------------------------------ | ----------------------------------------- |
| Sales quotation                | Catalogue/Commercial                      |
| Sales order                    | Sales                                     |
| Stock reservation confirmation | Inventory                                 |
| Allocation confirmation        | Inventory                                 |
| Backorder statement            | Inventory/Sales                           |
| Picking list                   | Inventory                                 |
| Pick ticket                    | Inventory                                 |
| Picking confirmation           | Inventory                                 |
| Packing list                   | Inventory                                 |
| Packing confirmation           | Inventory                                 |
| Goods issue note               | Inventory                                 |
| Goods dispatch note            | Inventory                                 |
| Delivery note                  | Inventory/Transport, according to meaning |
| Waybill                        | Transport                                 |
| Consignment note               | Transport                                 |
| Freight manifest               | Transport                                 |
| Proof of delivery              | Transport                                 |
| Sales invoice                  | Invoicing                                 |
| Customer return note           | Inventory                                 |
| Credit note                    | Invoicing                                 |

A delivery note documenting warehouse stock release and proof of delivery documenting recipient acceptance must remain distinguishable.

### 68\. Production and materials documents

| Document                         | Authoritative owner       |
| -------------------------------- | ------------------------- |
| Bill of materials                | Manufacturing             |
| Production order                 | Manufacturing             |
| Material requisition             | Manufacturing/Procurement |
| Material reservation note        | Inventory                 |
| Material issue note              | Inventory                 |
| Material return note             | Inventory                 |
| Material consumption sheet       | Inventory                 |
| Work-in-progress stock statement | Inventory                 |
| Finished goods receipt           | Inventory                 |
| Production output report         | Manufacturing             |
| Joint-product receipt            | Inventory                 |
| Byproduct receipt                | Inventory                 |
| Scrap receipt note               | Inventory                 |
| Assembly stock record            | Inventory                 |
| Disassembly stock record         | Inventory                 |
| Repackaging record               | Inventory                 |
| Production cost statement        | Costing                   |

### 69\. Counting and reconciliation documents

| Document                         | Operational owner |
| -------------------------------- | ----------------- |
| Stocktake plan                   | Inventory         |
| Physical inventory count sheet   | Inventory         |
| Cycle count sheet                | Inventory         |
| Blind count sheet                | Inventory         |
| Recount sheet                    | Inventory         |
| Stock verification report        | Inventory         |
| Stock discrepancy report         | Inventory         |
| Inventory adjustment request     | Inventory         |
| Stock adjustment note            | Inventory         |
| Stock reconciliation statement   | Inventory         |
| Batch reconciliation report      | Inventory         |
| Serial reconciliation report     | Inventory         |
| Stock loss report                | Inventory         |
| Shrinkage report                 | Inventory         |
| Unresolved discrepancy statement | Inventory         |

### 70\. Quality and traceability documents

| Document                     | Authoritative owner         |
| ---------------------------- | --------------------------- |
| Quality inspection checklist | Inventory                   |
| Receiving quality report     | Inventory                   |
| Certificate of analysis      | External authorised issuer  |
| Certificate of conformity    | External authorised issuer  |
| Batch register               | Inventory                   |
| Lot register                 | Inventory                   |
| Serial number register       | Inventory                   |
| Batch genealogy report       | Inventory                   |
| Product traceability report  | Inventory                   |
| Stock condition report       | Inventory                   |
| Quarantine note              | Inventory                   |
| Quarantine release record    | Inventory                   |
| Nonconformance report        | Inventory/Quality authority |
| Defect report                | Inventory                   |
| Product recall notice        | Authorised recall authority |
| Recall stock report          | Inventory                   |
| Recall reconciliation report | Inventory                   |
| Expiry report                | Inventory                   |
| Cold-chain temperature log   | Inventory/Transport         |
| Temperature excursion report | Inventory/Transport         |

### 71\. Ownership and custody documents

| Document                          | Authoritative owner          |
| --------------------------------- | ---------------------------- |
| Consignment agreement             | Contracts                    |
| Consignment stock register        | Inventory                    |
| Consignment receipt note          | Inventory                    |
| Consignment consumption statement | Inventory                    |
| Consignment return note           | Inventory                    |
| Customer-owned stock statement    | Inventory                    |
| Supplier-owned stock statement    | Inventory                    |
| Warehouse custody receipt         | Inventory                    |
| Custody handover note             | Inventory/Transport          |
| Warehouse receipt                 | Applicable authorised issuer |
| Container contents statement      | Inventory                    |
| Reusable packaging issue note     | Inventory                    |
| Reusable packaging return note    | Inventory                    |

Negotiable warehouse receipts and other documents that create financial or legal rights shall require the appropriate contractual and financial authority.

### 72\. Financial inventory documents

| Document                                   | Authoritative owner        |
| ------------------------------------------ | -------------------------- |
| Inventory valuation statement              | Inventory/Accounting       |
| FIFO cost allocation statement             | Inventory                  |
| Weighted-average cost statement            | Inventory                  |
| Cost layer report                          | Inventory                  |
| Cost of goods sold statement               | Accounting/Reporting       |
| Landed cost allocation statement           | Costing                    |
| Inventory cost reconciliation              | Inventory/Accounting       |
| Net realisable value assessment            | Accounting                 |
| Inventory write-down evidence              | Inventory                  |
| Inventory write-down statement             | Accounting                 |
| Inventory write-down reversal              | Accounting                 |
| Gross profit statement                     | Reporting                  |
| Inventory turnover report                  | Analytics/Reporting        |
| Inventory financial control reconciliation | Ledger Services/Accounting |
| Financial statements                       | Accounting/Reporting       |

### 73\. Loss, disposal and environmental documents

| Document                                  | Authoritative owner     |
| ----------------------------------------- | ----------------------- |
| Damaged stock report                      | Inventory               |
| Spoilage report                           | Inventory               |
| Expired stock report                      | Inventory               |
| Stock disposal request                    | Inventory               |
| Stock disposal note                       | Inventory               |
| Destruction certificate                   | Authorised issuer       |
| Waste transfer note                       | Inventory/Environmental |
| Recycling record                          | Inventory               |
| Salvage recovery record                   | Inventory               |
| Material recovery statement               | Inventory               |
| Insurance loss evidence                   | Inventory               |
| Insurance claim                           | Insurance               |
| Environmental material consumption report | Environmental           |
| Waste and emissions report                | Environmental           |

### 74\. Planning documents

| Document                        | Authoritative owner                |
| ------------------------------- | ---------------------------------- |
| Inventory plan                  | Inventory                          |
| Replenishment plan              | Inventory                          |
| Reorder proposal                | Inventory                          |
| Material requirement reference  | Manufacturing                      |
| Stock shortage statement        | Inventory                          |
| Expected stock statement        | Inventory                          |
| Demand forecast                 | Analytics/Intelligence             |
| Safety stock assessment         | Inventory with calculation binding |
| Inventory optimisation proposal | Intelligence                       |
| Warehouse capacity plan         | Inventory                          |

### 75\. Inventory document bindings

```text
src/document_binding/
├── mod.rs
├── document_context.rs
├── document_type_reference.rs
├── document_schema_reference.rs
├── document_revision_reference.rs
├── document_generation_request.rs
├── document_validation.rs
├── document_relationship.rs
│
├── receiving/
│   ├── mod.rs
│   ├── goods_received_note.rs
│   ├── receiving_inspection.rs
│   └── receiving_discrepancy.rs
│
├── stock/
│   ├── mod.rs
│   ├── stock_card.rs
│   ├── stock_register.rs
│   ├── bin_card.rs
│   └── stock_statement.rs
│
├── movements/
│   ├── mod.rs
│   ├── stock_issue_note.rs
│   ├── stock_transfer_note.rs
│   ├── stock_return_note.rs
│   └── stock_adjustment_note.rs
│
├── fulfilment/
│   ├── mod.rs
│   ├── picking_list.rs
│   ├── packing_list.rs
│   └── dispatch_note.rs
│
├── verification/
│   ├── mod.rs
│   ├── stock_count_sheet.rs
│   ├── reconciliation_statement.rs
│   └── traceability_report.rs
│
└── valuation/
    ├── mod.rs
    ├── valuation_statement.rs
    ├── cost_layer_statement.rs
    └── valuation_reconciliation.rs
```

These files shall supply typed operational data to Documents, not implement independent document engines.

### 76\. Document lifecycle

Every applicable inventory document shall support the previously discussed universal document lifecycle:

```text
Create / Receive / Scan / Import
    → Classify
    → Extract
    → Validate
    → Review
    → Authorise
    → Sign where required
    → Process operational facts
    → Process financial facts where applicable
    → Issue
    → Distribute
    → Verify
    → Archive
```

Documents shall support applicable multilingual templates, custom fields, numbering, revision history, signatures, QR verification, attachments, encryption, retention, legal holds, accessibility and offline operation.

### PART L — Security

### 77\. Zero-trust inventory operations

```text
src/security/
├── mod.rs
├── inventory_security_context.rs
├── security_decision_binding.rs
│
├── authorisation/
│   ├── mod.rs
│   ├── warehouse_authorisation.rs
│   ├── stock_movement_authorisation.rs
│   ├── reservation_authorisation.rs
│   ├── adjustment_authorisation.rs
│   ├── valuation_authorisation.rs
│   ├── disposal_authorisation.rs
│   └── disclosure_authorisation.rs
│
├── guards/
│   ├── mod.rs
│   ├── tenant_scope_guard.rs
│   ├── book_scope_guard.rs
│   ├── warehouse_scope_guard.rs
│   ├── ownership_guard.rs
│   ├── revision_guard.rs
│   ├── quantity_guard.rs
│   └── evidence_guard.rs
│
└── evidence/
    ├── mod.rs
    ├── decision_reference.rs
    ├── approval_reference.rs
    ├── override_reference.rs
    └── operational_change_evidence.rs
```

Inventory shall reuse the expanded Security contract you previously described.

It shall not duplicate:

* Authentication.

* RBAC or ABAC.

* General security policy evaluation.

* Approval engines.

* Cryptographic algorithms.

* Key management.

* Access-evidence infrastructure.

* Security incident-response infrastructure.

Inventory shall enforce its own domain invariants in addition to authoritative security decisions.

A user having permission to issue stock does not mean that the user may issue unavailable or prohibited stock.

### PART LI — Privacy and commercial confidentiality

### 78\. Information protection

```text
src/privacy/
├── mod.rs
├── supplier_confidentiality.rs
├── customer_confidentiality.rs
├── stock_location_confidentiality.rs
├── inventory_cost_visibility.rs
├── commercial_price_visibility.rs
├── ownership_visibility.rs
├── field_visibility_binding.rs
├── disclosure_binding.rs
├── retention_binding.rs
└── privacy_verification.rs
```

A warehouse employee may require permission to see physical quantities without permission to see acquisition costs, supplier agreements or financial margins.

Stock visibility must be configurable within the authoritative security model.

### PART LII — Concurrency

### 79\. Concurrent inventory operations

```text
src/concurrency/
├── mod.rs
├── expected_revision.rs
├── conditional_update.rs
├── stock_position_conflict.rs
├── reservation_conflict.rs
├── movement_conflict.rs
├── serial_assignment_conflict.rs
├── batch_allocation_conflict.rs
├── count_conflict.rs
├── cost_layer_conflict.rs
├── ownership_conflict.rs
├── fencing_binding.rs
└── concurrency_verification.rs
```

| Concurrent operation                        | Required outcome                       |
| ------------------------------------------- | -------------------------------------- |
| Two users reserve the final item            | Only eligible allocation succeeds      |
| Two users issue the same serialised item    | Duplicate issue prevented              |
| Two receipts update one stock position      | No lost quantity updates               |
| Stock is counted during a sale              | Snapshot and movement reconciliation   |
| Two sales consume one FIFO layer            | No duplicate cost allocation           |
| A batch is quarantined during picking       | Eligibility revalidated                |
| Transfer and disposal target the same stock | Conflicting commitments prevented      |
| Price changes during fulfilment             | Accepted commercial snapshot preserved |
| A reservation expires during fulfilment     | Deterministic transition outcome       |
| An adjustment races with a stock issue      | Authoritative revision validated       |

Inventory shall define the required concurrency semantics.

Database and Runtime shall implement the approved transaction, isolation, locking, coordination and fencing mechanisms.

### PART LIII — Idempotency

### 80\. Duplicate-safe inventory operations

```text
src/idempotency/
├── mod.rs
├── operation_identity.rs
├── request_fingerprint_binding.rs
├── operation_receipt_binding.rs
├── duplicate_operation.rs
├── conflicting_request.rs
├── replay_validation.rs
└── idempotency_verification.rs
```

Every committed inventory command shall have a stable operation identity.

An identical retry shall return the applicable existing result without repeating the movement.

An operation identifier reused with different content shall produce a conflict.

This applies to receiving, issuing, transfers, reservations, counting adjustments, cost allocations and financial recognition requests.

### PART LIV — Offline-first inventory

### 81\. Disconnected stock operations

```text
src/offline/
├── mod.rs
├── offline_inventory_context.rs
├── local_stock_snapshot.rs
├── local_item_snapshot.rs
├── local_receiving.rs
├── local_stock_issue.rs
├── local_stock_count.rs
├── local_consumption.rs
├── local_document_capture.rs
├── delegated_authority.rs
├── delegated_quantity.rs
├── deferred_verification.rs
├── provisional_operation.rs
├── sync_binding.rs
├── conflict_policy.rs
└── offline_verification.rs
```

### Offline operational guarantees

| Operation                        | Offline behaviour                                 |
| -------------------------------- | ------------------------------------------------- |
| Scan inventory items             | Supported using available local definitions       |
| Record physical count            | Supported                                         |
| Receive goods                    | Subject to local authority                        |
| Record stock consumption         | Supported under applicable authority              |
| Issue locally controlled stock   | Supported                                         |
| Reserve remotely shared stock    | Requires delegated quantity or provisional status |
| Verify remote stock availability | Limited by snapshot freshness                     |
| Allocate shared serialised stock | Requires exclusive authority                      |
| Process financial recognition    | Subject to local financial authority              |
| Synchronise movements            | When connectivity becomes available               |

### 82\. Delegated stock quantities

### Offline stock allocation example

100 units available across independently operating devices

40

30

30

Device A delegated quantity

40 units

Device B delegated quantity

30 units

Undelegated quantity

30 units

Each disconnected device can commit only within its valid delegated authority.

This approach prevents unrestricted offline devices from independently selling the same shared stock.

Immediate global consistency and unrestricted disconnected commitments cannot both be guaranteed.

### PART LV — Distributed inventory

### 83\. Distributed stock authority

```text
src/distributed/
├── mod.rs
├── distributed_context.rs
│
├── partitioning/
│   ├── mod.rs
│   ├── organisation_partition.rs
│   ├── book_partition.rs
│   ├── warehouse_partition.rs
│   ├── location_partition.rs
│   └── stock_position_partition.rs
│
├── coordination/
│   ├── mod.rs
│   ├── stock_authority_binding.rs
│   ├── ownership_epoch.rs
│   ├── lease_binding.rs
│   ├── fencing_binding.rs
│   └── authority_transfer.rs
│
└── consistency/
    ├── mod.rs
    ├── quantity_consistency.rs
    ├── reservation_consistency.rs
    ├── serial_consistency.rs
    ├── cost_layer_consistency.rs
    ├── transfer_consistency.rs
    └── distributed_verification.rs
```

Inventory shall not implement a competing distributed database, consensus protocol or replication engine.

Independent organisations, warehouses and stock partitions shall continue authorised operations when unrelated partitions fail.

### PART LVI — Federation

### 84\. Federated inventory networks

```text
src/federation/
├── mod.rs
├── federated_inventory_reference.rs
├── federated_warehouse_reference.rs
├── external_stock_reference.rs
├── availability_disclosure.rs
├── shared_reservation_binding.rs
├── inter_operator_transfer.rs
├── third_party_custody_binding.rs
├── ownership_transfer_binding.rs
├── federated_reconciliation.rs
└── federation_verification.rs
```

Independent organisations shall be able to cooperate without surrendering their data or stock authority to a central Vimbai installation.

External availability disclosures must retain freshness and authority information.

### PART LVII — Resilience and recovery

### 85\. Inventory recovery architecture

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── interrupted_receipt.rs
├── interrupted_issue.rs
├── interrupted_transfer.rs
├── interrupted_reservation.rs
├── interrupted_count.rs
├── interrupted_adjustment.rs
├── interrupted_cost_allocation.rs
├── uncertain_operation.rs
├── stock_projection_reconstruction.rs
├── cost_layer_reconstruction.rs
├── reservation_reconciliation.rs
├── financial_recognition_reconciliation.rs
├── recovery_checkpoint_binding.rs
└── recovery_verification.rs
```

### Mandatory failure behaviour

| Failure                     | Required response                            |
| --------------------------- | -------------------------------------------- |
| Power loss                  | Recover committed movements                  |
| Network interruption        | Continue permitted local operations          |
| Duplicate scanning          | Prevent unintended duplicate effects         |
| Database interruption       | Return accurate failure or uncertain outcome |
| Corrupted stock projection  | Reconstruct from authoritative records       |
| Interrupted transfer        | Reconcile source, transit and destination    |
| Failed accounting operation | Preserve pending recognition                 |
| Failed document generation  | Preserve committed operational facts         |
| Failed notification         | Preserve inventory operation                 |
| Stale external availability | Prevent false confirmation                   |
| Warehouse failure           | Isolate affected warehouse                   |
| Organisation failure        | Preserve unrelated organisations             |

### PART LVIII — Inventory events

### 86\. Domain event definitions

```text
src/events/
├── mod.rs
├── event_definition.rs
├── event_registry.rs
├── event_context.rs
│
├── stock/
│   ├── mod.rs
│   ├── stock_received.rs
│   ├── stock_issued.rs
│   ├── stock_consumed.rs
│   ├── stock_adjusted.rs
│   └── stock_disposed.rs
│
├── reservations/
│   ├── mod.rs
│   ├── stock_reserved.rs
│   ├── reservation_released.rs
│   ├── reservation_expired.rs
│   └── reservation_fulfilled.rs
│
├── transfers/
│   ├── mod.rs
│   ├── transfer_started.rs
│   ├── transfer_dispatched.rs
│   ├── transfer_received.rs
│   └── transfer_completed.rs
│
├── quality/
│   ├── mod.rs
│   ├── stock_quarantined.rs
│   ├── stock_released.rs
│   ├── stock_expired.rs
│   └── recall_restriction_applied.rs
│
├── valuation/
│   ├── mod.rs
│   ├── cost_layer_established.rs
│   ├── cost_layer_consumed.rs
│   └── valuation_adjusted.rs
│
└── publication_binding.rs
```

Inventory owns event meaning.

Platform Events owns event publication and distribution. Webhooks owns authorised external delivery. Notifications owns communication.

A notification failure must not reverse a committed inventory operation.

### PART LIX — Persistence

### 87\. Storage contracts

```text
src/storage/
├── mod.rs
├── repository_contract.rs
├── item_repository.rs
├── warehouse_repository.rs
├── location_repository.rs
├── stock_position_repository.rs
├── movement_repository.rs
├── reservation_repository.rs
├── allocation_repository.rs
├── batch_repository.rs
├── serial_repository.rs
├── count_repository.rs
├── cost_layer_repository.rs
├── reconciliation_repository.rs
│
├── requirements/
│   ├── mod.rs
│   ├── uniqueness.rs
│   ├── indexing.rs
│   ├── transactions.rs
│   ├── isolation.rs
│   ├── pagination.rs
│   ├── snapshot_consistency.rs
│   └── retention.rs
│
└── storage_verification.rs
```

Inventory shall remain database-neutral.

SQLite and PostgreSQL adapters must satisfy the same authoritative Inventory contracts.

Stock positions and other derived projections must be independently reconcilable against authoritative movements.

### PART LX — Queries and continuous reporting

### 88\. Inventory information access

```text
src/queries/
├── mod.rs
├── query_context.rs
├── query_scope.rs
├── snapshot_reference.rs
├── pagination_binding.rs
│
├── stock/
│   ├── mod.rs
│   ├── stock_on_hand.rs
│   ├── stock_availability.rs
│   ├── stock_by_location.rs
│   ├── stock_by_owner.rs
│   ├── stock_by_condition.rs
│   └── stock_as_of.rs
│
├── movements/
│   ├── mod.rs
│   ├── movement_history.rs
│   ├── receipt_history.rs
│   ├── issue_history.rs
│   └── transfer_history.rs
│
├── traceability/
│   ├── mod.rs
│   ├── batch_history.rs
│   ├── serial_history.rs
│   ├── expiry_status.rs
│   └── custody_history.rs
│
├── valuation/
│   ├── mod.rs
│   ├── cost_layer_status.rs
│   ├── valuation_snapshot.rs
│   ├── valuation_as_of.rs
│   └── recognition_status.rs
│
└── reconciliation/
    ├── mod.rs
    ├── count_status.rs
    ├── unresolved_discrepancies.rs
    └── reconciliation_summary.rs
```

Every authorised as-of query shall identify the applicable time, checkpoint, scope and completeness.

Historical stock reports must not be reconstructed using current prices or policies unless explicitly presented as a separate restated or simulated view.

### PART LXI — Import, export and migration

### 89\. Inventory data portability

```text
src/portability/
├── mod.rs
├── portability_context.rs
│
├── import/
│   ├── mod.rs
│   ├── import_request.rs
│   ├── import_manifest.rs
│   ├── product_reference_mapping.rs
│   ├── warehouse_import.rs
│   ├── location_import.rs
│   ├── opening_stock_import.rs
│   ├── batch_import.rs
│   ├── serial_import.rs
│   ├── movement_import.rs
│   ├── cost_layer_import.rs
│   ├── document_extraction_binding.rs
│   ├── staged_validation.rs
│   ├── duplicate_detection_binding.rs
│   ├── import_checkpoint.rs
│   └── import_receipt.rs
│
└── export/
    ├── mod.rs
    ├── export_request.rs
    ├── export_scope.rs
    ├── export_snapshot.rs
    ├── stock_export.rs
    ├── movement_export.rs
    ├── batch_export.rs
    ├── serial_export.rs
    ├── valuation_export.rs
    ├── traceability_export.rs
    ├── disclosure_validation.rs
    ├── streaming_binding.rs
    └── export_receipt.rs
```

Users shall be able to migrate inventory from spreadsheets, paper stock books, bin cards, invoices, goods received notes, POS systems, ERP systems and existing inventory management applications.

Multimodal and OCR+ shall extract information from historical documents.

Historical inventory imports must not automatically repost financial transactions already recognised elsewhere.

### 90\. Existing Assets migration

```text
src/migration/
├── mod.rs
├── legacy_inventory_contract.rs
├── legacy_valuation_input.rs
├── legacy_valuation_output.rs
├── legacy_method_mapping.rs
├── exact_money_conversion.rs
├── quantity_conversion.rs
├── historical_cost_mapping.rs
├── opening_position_migration.rs
├── migration_validation.rs
├── migration_reconciliation.rs
└── migration_receipt.rs

src/compatibility/
├── mod.rs
├── legacy_service_binding.rs
├── legacy_request_adapter.rs
├── legacy_response_adapter.rs
├── contract_version_mapping.rs
├── deprecation_binding.rs
└── compatibility_verification.rs
```

The migration shall preserve existing service contracts where required.

The old Assets inventory service may remain temporarily as a compatibility facade, provided it delegates to the authoritative implementation rather than maintain duplicate algorithms.

### PART LXII — Encrypted Books integration

### 91\. Inventory portability and sovereignty

Inventory shall integrate with the proposed Books architecture and encrypted container formats discussed previously.

| Format     | Inventory contribution                               |
| ---------- | ---------------------------------------------------- |
| .vbook     | Complete authorised inventory component              |
| .vbooks    | Inventory belonging to independently encrypted Books |
| .vbackup   | Inventory snapshots and recovery information         |
| .vdelta    | Authorised inventory changes                         |
| .vdoc      | Individual encrypted inventory documents             |
| .vtemplate | Inventory document and configuration templates       |

Inventory shall not implement the encryption container format.

It shall define its component inventory, snapshot requirements, dependency references, restoration invariants and reconciliation requirements.

Books shall own container composition, encryption, import and export coordination.

### PART LXIII — Resource management

### 92\. Inventory workload contracts

```text
src/workloads/
├── mod.rs
├── workload_context.rs
├── stock_movement_workload.rs
├── reservation_workload.rs
├── receiving_workload.rs
├── picking_workload.rs
├── counting_workload.rs
├── valuation_workload.rs
├── telemetry_workload.rs
├── bulk_operation.rs
├── streaming_binding.rs
├── backpressure_binding.rs
├── resource_budget_binding.rs
└── workload_verification.rs
```

Inventory shall support deployments ranging from a low-powered mobile device to distributed enterprise infrastructure.

No arbitrary business ceiling shall be imposed on items, warehouses, locations, batches, serials, movements or reservations.

Configurable memory budgets, safe pagination, bounded queues, workload isolation and resource protection remain mandatory.

### PART LXIV — Declarative inventory configuration

### 93\. Capability catalogue

```text
inventory/catalog/
├── schemas/
│   ├── inventory-configuration.schema.json
│   ├── tracking-capability.schema.json
│   ├── storage-constraint.schema.json
│   ├── stock-policy.schema.json
│   └── replenishment-policy.schema.json
│
├── capabilities/
│   ├── quantity_tracking/
│   ├── location_tracking/
│   ├── batch_tracking/
│   ├── serial_tracking/
│   ├── expiry_tracking/
│   ├── condition_tracking/
│   ├── ownership_tracking/
│   ├── reservation/
│   ├── consignment/
│   ├── production_stock/
│   └── valuation/
│
├── constraints/
│   ├── quantity/
│   ├── storage/
│   ├── handling/
│   ├── quality/
│   └── availability/
│
└── compatibility/
```

These are declarative capabilities rather than hardcoded industry profiles.

A household and a pharmaceutical distributor shall use the same underlying inventory architecture with different authorised configurations.

### PART LXV — Inventory policies

### 94\. Domain-specific policy definitions

```text
inventory/policies/
├── README.md
├── schemas/
├── quantity_precision/
├── negative_stock/
├── stock_availability/
├── reservations/
├── allocation/
├── stock_rotation/
├── batch_tracking/
├── serial_tracking/
├── expiry/
├── storage_compatibility/
├── quality/
├── counting/
├── adjustments/
├── replenishment/
├── valuation_binding/
├── consignment/
├── ownership/
└── disposition/
```

Policies must be versioned, authorised, traceable and validated.

Financial valuation policies remain subordinate to Accounting and the applicable reporting framework.

Negative stock shall not be silently accepted. If an authorised operational deficit policy is supported, it must identify the deficit explicitly and prevent false valuation or availability claims.

### PART LXVI — International interoperability

### 95\. Standards bindings

```text
inventory/standards/
├── README.md
│
├── identification/
│   ├── gs1/
│   ├── gtin/
│   ├── gln/
│   └── sscc/
│
├── traceability/
│   ├── epcis/
│   ├── core_business_vocabulary/
│   └── iso_22005/
│
├── quality/
│   ├── iso_9001_references/
│   └── iso_22000_references/
│
├── accounting/
│   ├── ias_2_binding/
│   ├── ipsas_12_binding/
│   └── national_framework_bindings/
│
└── exchange/
    ├── ubl/
    ├── un_edifact/
    └── external_inventory_mapping/
```

These are proposed interoperability targets, not claims of existing conformance or certification.

Common Standards shall own general standard definitions where established. Inventory shall retain its specific mappings and conformance requirements.

### PART LXVII — Machine-readable contracts

### 96\. Contract families

```text
inventory/contracts/
├── README.md
├── ownership-registry.json
├── requirements-registry.json
├── compatibility-registry.json
│
├── entities/
│   ├── inventory-item.schema.json
│   ├── warehouse.schema.json
│   ├── stock-location.schema.json
│   ├── stock-position.schema.json
│   ├── stock-movement.schema.json
│   ├── stock-receipt.schema.json
│   ├── stock-issue.schema.json
│   ├── stock-transfer.schema.json
│   ├── reservation.schema.json
│   ├── allocation.schema.json
│   ├── batch.schema.json
│   ├── serial.schema.json
│   ├── condition.schema.json
│   ├── stock-count.schema.json
│   ├── stock-adjustment.schema.json
│   ├── cost-layer.schema.json
│   ├── cost-allocation.schema.json
│   ├── valuation-snapshot.schema.json
│   └── reconciliation.schema.json
│
├── commands/
├── queries/
├── events/
├── receipts/
├── errors/
├── state_machines/
├── integration/
└── conformance/
```

Public cross-component contracts must reconcile with the authoritative root contract registry and Wire adapter.

There shall be one normative definition of each published contract.

### PART LXVIII — Technical specifications

### 97\. Normative specifications

```text
inventory/specifications/
├── INVENTORY-IDENTITY.md
├── INVENTORY-QUANTITIES.md
├── INVENTORY-STOCK-POSITIONS.md
├── INVENTORY-MOVEMENTS.md
├── INVENTORY-AVAILABILITY.md
├── INVENTORY-RESERVATIONS.md
├── INVENTORY-ALLOCATIONS.md
├── INVENTORY-TRANSFERS.md
├── INVENTORY-BATCHES.md
├── INVENTORY-SERIALS.md
├── INVENTORY-TRACEABILITY.md
├── INVENTORY-OWNERSHIP.md
├── INVENTORY-CUSTODY.md
├── INVENTORY-COUNTING.md
├── INVENTORY-VALUATION.md
├── INVENTORY-COST-LAYERS.md
├── INVENTORY-RECONCILIATION.md
├── INVENTORY-OFFLINE-AUTHORITY.md
├── INVENTORY-FEDERATION.md
└── INVENTORY-EVENTS.md
```

Each specification shall establish precise invariants, valid transitions, inputs, outputs, failure behaviour and verification requirements.

### PART LXIX — Fundamental engineering guarantees

### 98\. Mandatory inventory invariants

| ID      | Guarantee                                       |
| ------- | ----------------------------------------------- |
| INV-001 | Stable inventory identities                     |
| INV-002 | Book and tenant isolation                       |
| INV-003 | Explicit stock ownership                        |
| INV-004 | Explicit physical custody                       |
| INV-005 | Exact authoritative quantities                  |
| INV-006 | Exact monetary inputs                           |
| INV-007 | Compatible measurement units                    |
| INV-008 | Durable stock movement history                  |
| INV-009 | Atomic operational commitments                  |
| INV-010 | No lost concurrent updates                      |
| INV-011 | Duplicate-safe operations                       |
| INV-012 | No unauthorised negative availability           |
| INV-013 | Quantity conservation during internal transfers |
| INV-014 | Unique authoritative serial assignments         |
| INV-015 | Traceable batch genealogy                       |
| INV-016 | Reservation correctness                         |
| INV-017 | Cost-layer quantity consistency                 |
| INV-018 | No duplicate cost allocation                    |
| INV-019 | Historical cost preservation                    |
| INV-020 | Authorised valuation methods                    |
| INV-021 | No silent financial recognition                 |
| INV-022 | No duplicate financial ledger                   |
| INV-023 | Financial commitment receipt traceability       |
| INV-024 | Explicit provisional states                     |
| INV-025 | Deterministic validated processing              |
| INV-026 | Authorised stock corrections                    |
| INV-027 | Mandatory quality restrictions                  |
| INV-028 | Expiry and recall eligibility enforcement       |
| INV-029 | Traceable document relationships                |
| INV-030 | Independent operational verification            |
| INV-031 | Offline operational continuity                  |
| INV-032 | Delegated offline quantity correctness          |
| INV-033 | No silent critical conflict resolution          |
| INV-034 | Recoverable interrupted operations              |
| INV-035 | Independent organisation failure isolation      |
| INV-036 | Database neutrality                             |
| INV-037 | Self-hosting compatibility                      |
| INV-038 | Authorised data portability                     |
| INV-039 | No arbitrary business capacity ceilings         |
| INV-040 | Configurable resource budgets                   |
| INV-041 | Backward compatibility                          |
| INV-042 | Safe Rust                                       |
| INV-043 | No competing security engine                    |
| INV-044 | No competing document engine                    |
| INV-045 | No competing replication engine                 |
| INV-046 | No duplicate product master                     |
| INV-047 | No unauthorised money movement                  |
| INV-048 | Full requirement-to-evidence traceability       |

### PART LXX — Testing

### 99\. Verification structure

```text
inventory/tests/
├── support/
├── conformance/
├── integration/
├── foundation/
├── items/
├── warehouses/
├── locations/
├── stock/
├── movements/
├── receiving/
├── putaway/
├── storage_operations/
├── reservations/
├── allocations/
├── picking/
├── packing/
├── dispatch/
├── transfers/
├── batches/
├── serials/
├── expiry/
├── measurements/
├── ownership/
├── custody/
├── quality/
├── recalls/
├── returns/
├── consumption/
├── production_stock/
├── composition/
├── containers/
├── counting/
├── adjustments/
├── losses/
├── disposition/
├── replenishment/
├── planning/
├── valuation/
├── cost_layers/
├── landed_cost/
├── subsequent_measurement/
├── financial_integration/
├── reconciliation/
├── integration_contracts/
├── traceability/
├── identification/
├── observations/
├── storage_constraints/
├── commodity_stock/
├── agricultural_stock/
├── document_binding/
├── performance/
├── intelligence/
├── security/
├── privacy/
├── concurrency/
├── idempotency/
├── offline/
├── distributed/
├── federation/
├── recovery/
├── portability/
├── migration/
├── compatibility/
├── property_based/
├── model_based/
├── fault_injection/
└── scale/
```

### 100\. Mandatory acceptance scenarios

| Scenario                                       | Expected outcome                          |
| ---------------------------------------------- | ----------------------------------------- |
| Register inventory against an existing product | No duplicate product master               |
| Receive 100 units                              | Authoritative stock increases by 100      |
| Issue 30 units                                 | Eligible stock decreases by 30            |
| Retry the same receipt                         | No duplicate stock increase               |
| Reserve final available unit concurrently      | Only eligible commitment succeeds         |
| Issue unavailable stock                        | Rejected or explicitly authorised deficit |
| Transfer stock between warehouses              | Total quantity conserved                  |
| Receive partial transfer                       | Remaining transit quantity preserved      |
| Assign duplicate serial number                 | Conflicting assignment rejected           |
| Split a batch                                  | Genealogy and quantities preserved        |
| Quarantine a batch                             | Prohibited allocation prevented           |
| Expired regulated stock selected               | Applicable restriction enforced           |
| Count stock during ongoing sales               | Consistent reconciliation                 |
| Receive consigned stock                        | No automatic financial asset recognition  |
| Consume production materials                   | Validated consumption facts produced      |
| Return unused materials                        | Correct operational restoration           |
| Consume FIFO layers concurrently               | No duplicate cost allocation              |
| Apply incompatible valuation method            | Rejected                                  |
| Import historical movements                    | No unintended financial reposting         |
| Accounting unavailable                         | Pending recognition preserved             |
| Power failure during transfer                  | Recoverable operation                     |
| Cross-Book stock access attempted              | Rejected                                  |
| Offline delegated quantity exhausted           | Further authoritative issue prevented     |
| Restore stock projection                       | Matches authoritative movement history    |
| External provider unavailable                  | Unrelated operations continue             |
| Unauthorised stock-cost disclosure             | Rejected                                  |
| Unsafe Rust introduced                         | Verification failure                      |

### PART LXXI — Benchmarks

### 101\. Performance assurance

```text
inventory/benches/
├── item_registration.rs
├── stock_position_lookup.rs
├── warehouse_lookup.rs
├── stock_receiving.rs
├── stock_issuing.rs
├── concurrent_reservations.rs
├── concurrent_movements.rs
├── serial_lookup.rs
├── batch_traceability.rs
├── warehouse_transfers.rs
├── stock_counting.rs
├── fifo_allocation.rs
├── weighted_average_binding.rs
├── cost_layer_reconciliation.rs
├── bulk_import.rs
├── telemetry_streaming.rs
├── distributed_stock.rs
├── tenant_isolation.rs
├── offline_operations.rs
├── recovery.rs
└── large_inventory_network.rs
```

Benchmarks shall measure throughput, latency, memory, storage growth, contention, recovery time and correctness.

Performance targets must be supported by evidence rather than assumed from the architecture.

### PART LXXII — Fixtures and examples

### 102\. Verification datasets

```text
inventory/fixtures/
├── synthetic_products/
├── warehouses/
├── locations/
├── stock_positions/
├── movements/
├── reservations/
├── transfers/
├── batches/
├── serials/
├── expiry/
├── counts/
├── cost_layers/
├── valuations/
├── documents/
├── legacy_assets_inventory/
├── corrupted_inputs/
├── concurrent_operations/
├── offline_operations/
├── recovery_scenarios/
└── interoperability/
```

### 103\. Executable examples

```text
inventory/examples/
├── household_inventory.rs
├── small_retail_shop.rs
├── wholesale_inventory.rs
├── warehouse_operations.rs
├── fuel_stock_management.rs
├── transport_spare_parts.rs
├── pharmaceutical_batches.rs
├── agricultural_produce.rs
├── production_materials.rs
├── consignment_inventory.rs
├── concurrent_reservations.rs
├── offline_stock_issuing.rs
├── fifo_valuation.rs
├── stock_counting.rs
├── stock_reconciliation.rs
└── financial_integration.rs
```

Examples shall illustrate use cases without embedding industry-specific assumptions into the canonical implementation.

### PART LXXIII — Comprehensive engineering documentation

### 104\. Master documents

```text
inventory/
├── AGENTS.md
├── README.md
├── CHANGELOG.md
├── INVENTORY-DESIGN.md
└── INVENTORY-CONTRACT.md
```

`INVENTORY-DESIGN.md` shall establish the complete architecture.

`INVENTORY-CONTRACT.md` shall establish normative responsibilities, interfaces, invariants and acceptance requirements.

### 105\. Supporting engineering documents

```text
inventory/docs/
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── STATE_MACHINES.md
├── QUANTITY_INTEGRITY.md
├── MONETARY_INTEGRITY.md
├── STOCK_MOVEMENT_INTEGRITY.md
├── COST_LAYER_INTEGRITY.md
├── VALUATION.md
├── STOCK_AVAILABILITY.md
├── CONFIGURATION.md
├── EXTENSIBILITY.md
│
├── CATALOGUE_INTEGRATION.md
├── ASSETS_INTEGRATION.md
├── PROCUREMENT_INTEGRATION.md
├── SALES_INTEGRATION.md
├── MANUFACTURING_INTEGRATION.md
├── TRANSPORT_INTEGRATION.md
├── COSTING_INTEGRATION.md
├── INSURANCE_INTEGRATION.md
├── CONTRACTS_INTEGRATION.md
├── INVOICING_INTEGRATION.md
├── PAYMENTS_INTEGRATION.md
├── RECEIVABLES_INTEGRATION.md
├── PAYABLES_INTEGRATION.md
├── TAXATION_INTEGRATION.md
├── ACCOUNTING_INTEGRATION.md
├── LEDGER_INTEGRATION.md
├── REPORTING_INTEGRATION.md
├── ENVIRONMENTAL_INTEGRATION.md
├── INTELLIGENCE_INTEGRATION.md
├── DOCUMENTS_INTEGRATION.md
├── MULTIMODAL_INTEGRATION.md
├── SECURITY_INTEGRATION.md
├── PLATFORM_IDENTITY_INTEGRATION.md
├── DOMAIN_IDENTITY_INTEGRATION.md
├── ACCESS_CONTROL_INTEGRATION.md
├── BOOKS_INTEGRATION.md
├── TENANCY_INTEGRATION.md
├── COMPLIANCE_INTEGRATION.md
├── AUDIT_INTEGRATION.md
├── APPLICATION_INTEGRATION.md
├── RUNTIME_INTEGRATION.md
├── DATABASE_INTEGRATION.md
├── EVENTS_INTEGRATION.md
├── NOTIFICATIONS_INTEGRATION.md
├── INTEGRATIONS_CONTRACT.md
│
├── PRIVACY.md
├── CONCURRENCY.md
├── IDEMPOTENCY.md
├── OFFLINE_INTEGRATION.md
├── DISTRIBUTED_OPERATIONS.md
├── FEDERATION.md
├── RESILIENCE.md
├── RECOVERY.md
├── RESOURCE_MANAGEMENT.md
├── SCALABILITY.md
├── INTEROPERABILITY.md
├── ACCESSIBILITY.md
├── INTERNATIONALISATION.md
├── MIGRATION.md
├── LEGACY_ASSETS_MIGRATION.md
├── COMPATIBILITY.md
├── VERIFICATION.md
├── IMPLEMENTATION_PLAN.md
└── READINESS.md
```

### 106\. Architecture documentation

```text
inventory/docs/architecture/
├── overview.md
├── domain-boundaries.md
├── dependency-architecture.md
├── canonical-model.md
├── inventory-identity.md
├── warehouse-model.md
├── location-model.md
├── stock-position-model.md
├── movement-model.md
├── receiving-model.md
├── putaway-model.md
├── reservation-model.md
├── allocation-model.md
├── picking-model.md
├── packing-model.md
├── dispatch-model.md
├── transfer-model.md
├── batch-model.md
├── serial-model.md
├── expiry-model.md
├── measurement-model.md
├── ownership-model.md
├── custody-model.md
├── quality-model.md
├── recall-model.md
├── returns-model.md
├── consumption-model.md
├── production-stock-model.md
├── stock-composition.md
├── container-model.md
├── counting-model.md
├── adjustment-model.md
├── loss-model.md
├── disposition-model.md
├── replenishment-model.md
├── planning-model.md
├── valuation-model.md
├── cost-layer-model.md
├── landed-cost-model.md
├── subsequent-measurement.md
├── financial-integration.md
├── reconciliation-model.md
├── traceability-model.md
├── identification-model.md
├── observation-model.md
├── document-integration.md
├── security-architecture.md
├── privacy-architecture.md
├── concurrency-model.md
├── offline-model.md
├── distributed-model.md
├── federation-model.md
├── recovery-model.md
└── scalability-model.md
```

### 107\. Subsystem documentation

Every subsystem and nested subsystem shall have an independent design contract.

```text
inventory/docs/subsystems/
├── foundation/
├── contracts/
├── configuration/
├── items/
├── warehouses/
├── locations/
├── stock/
├── movements/
├── receiving/
├── putaway/
├── storage_operations/
├── reservations/
├── allocations/
├── picking/
├── packing/
├── dispatch/
├── transfers/
├── batches/
├── serials/
├── expiry/
├── measurements/
├── ownership/
├── custody/
├── quality/
├── recalls/
├── returns/
├── consumption/
├── production_stock/
├── composition/
├── containers/
├── counting/
├── adjustments/
├── losses/
├── disposition/
├── replenishment/
├── planning/
├── valuation/
├── cost_layers/
├── landed_cost/
├── subsequent_measurement/
├── financial_integration/
├── reconciliation/
├── integration/
├── traceability/
├── identification/
├── observations/
├── storage_constraints/
├── commodity_stock/
├── agricultural_stock/
├── performance/
├── intelligence/
├── document_binding/
├── security/
├── privacy/
├── concurrency/
├── idempotency/
├── offline/
├── distributed/
├── federation/
├── recovery/
├── events/
├── storage/
├── queries/
├── portability/
├── migration/
├── compatibility/
└── workloads/
```

### 108\. Independent per-file documentation

The component documentation hierarchy shall mirror the complete source hierarchy.

```text
inventory/docs/components/
├── lib.md
├── error.md
│
├── movements/
│   ├── mod.md
│   ├── movement.md
│   ├── movement_identity.md
│   ├── movement_line.md
│   ├── movement_context.md
│   ├── movement_source.md
│   ├── movement_destination.md
│   ├── movement_receipt.md
│   ├── movement_registry.md
│   ├── types/
│   ├── execution/
│   └── corrections/
│
├── cost_layers/
│   ├── mod.md
│   ├── cost_layer.md
│   ├── cost_layer_identity.md
│   ├── cost_layer_registry.md
│   ├── cost_layer_source.md
│   ├── cost_layer_quantity.md
│   ├── cost_layer_amount.md
│   ├── cost_layer_currency.md
│   ├── cost_layer_revision.md
│   ├── allocation/
│   ├── restoration/
│   └── reconciliation/
│
└── ...every remaining source component
```

Each implementation file shall have an engineering contract containing:

```text
DOCUMENT_ID
COMPONENT_PATH
STATUS
PURPOSE
SCOPE
OWNERSHIP
RESPONSIBILITIES
NON_RESPONSIBILITIES
DEPENDENCIES
CONSUMERS
PUBLIC_CONTRACT
INPUTS
OUTPUTS
PRECONDITIONS
POSTCONDITIONS
DOMAIN_INVARIANTS
ALGORITHMS
STATE_MODEL
STATE_TRANSITIONS
VALIDATION
PERSISTENCE
QUANTITY_REQUIREMENTS
MEASUREMENT_REQUIREMENTS
MONETARY_REQUIREMENTS
VALUATION_REQUIREMENTS
SECURITY
PRIVACY
ATOMICITY
CONSISTENCY
ISOLATION
DURABILITY
DETERMINISM
IMMUTABILITY
CONCURRENCY
IDEMPOTENCY
TRACEABILITY
OFFLINE_BEHAVIOUR
DISTRIBUTED_BEHAVIOUR
RESOURCE_REQUIREMENTS
SCALABILITY
FAILURE_SEMANTICS
RECOVERY
OBSERVABILITY
COMPATIBILITY
TEST_REQUIREMENTS
ACCEPTANCE_CRITERIA
FREEZE_CRITERIA
TRACEABILITY_MATRIX
```

### 109\. Operations and verification documentation

```text
inventory/docs/
├── operations/
│   ├── deployment.md
│   ├── configuration.md
│   ├── warehouse-operations.md
│   ├── stock-counting.md
│   ├── valuation-operations.md
│   ├── resource-management.md
│   ├── operational-monitoring.md
│   ├── failure-handling.md
│   ├── disaster-recovery.md
│   ├── data-migration.md
│   └── troubleshooting.md
│
├── verification/
│   ├── test-strategy.md
│   ├── conformance-matrix.md
│   ├── quantity-integrity-verification.md
│   ├── valuation-verification.md
│   ├── financial-integrity-verification.md
│   ├── security-verification.md
│   ├── concurrency-verification.md
│   ├── offline-verification.md
│   ├── distributed-verification.md
│   ├── recovery-verification.md
│   ├── scalability-verification.md
│   └── acceptance-matrix.md
│
└── evidence/
    ├── repository-baseline.md
    ├── dependency-evidence.md
    ├── architectural-decisions.md
    ├── contract-reconciliation.md
    ├── legacy-migration-evidence.md
    ├── test-evidence/
    ├── benchmark-evidence/
    ├── security-evidence/
    └── readiness-evidence/
```

The required engineering traceability chain is:

```text
Institutional requirement
    → Architecture
    → Normative contract
    → Subsystem design
    → Per-file design
    → Implementation
    → Verification
    → Evidence
    → Readiness assessment
```

### PART LXXIV — User experience

### 110\. Illustrative Inventory workspace

### Inventory

Company Book · All warehouses

Inventory value

### $48,650

Illustrative carrying amount

Stock items

### 1,284

Distinct stocked products

Received today

### 386 units

Issued today

### 247 units

Stock positions

Available

75%

Reserved

15%

Quarantined

6%

In transit

4%

Items

Warehouses

Receive

Issue

Transfers

Stocktake

Batches

Valuation

Reports

Scan

Returns

Documents

Illustrative interface using fictional figures. Stock distribution assumes mutually exclusive display categories.

The actual interface belongs to the presentation layer.

Users shall only see functionality applicable to their Book, configured capabilities, permissions and commercial entitlements.

A household should not be overwhelmed with enterprise warehouse functionality.

### PART LXXV — Practical inventory valuation example

### 111\. Interactive inventory simulator

The following demonstrates why Inventory must support different valuation policies while preserving the same physical quantities.

### Inventory valuation simulator

Two purchase batches · Illustrative USD calculation

First batch quantity

100

Second batch quantity

100

First batch unit cost ($)

Second batch unit cost ($)

Units sold

150

Selling price per unit ($)

Valuation method

FIFO

Weighted average

LIFO — restricted by framework

Sales revenue

### $3,000.00

Cost of goods sold

### $1,600.00

Gross profit

### $1,400.00

Closing inventory value

### $600.00

Remaining stock

### 50 units

Gross margin

### 46.67%

Cost of goods sold comparison

FIFO

$1,600.00

Weighted average

$1,650.00

LIFO

$1,700.00

This educational simulator uses simplified arithmetic. Production Inventory must use authoritative exact monetary and quantity representations.

The physical quantity remaining is independent of the selected financial cost formula.

### PART LXXVI — Consolidated crate structure

### 112\. Complete proposed Inventory crate

```text
rust/crates/domains/inventory/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── CHANGELOG.md
├── INVENTORY-DESIGN.md
├── INVENTORY-CONTRACT.md
│
├── contracts/
├── specifications/
├── catalog/
├── policies/
├── standards/
├── migrations/
├── locales/
├── fixtures/
├── docs/
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   ├── foundation/
│   ├── contracts/
│   ├── configuration/
│   ├── items/
│   ├── warehouses/
│   ├── locations/
│   ├── stock/
│   ├── movements/
│   ├── receiving/
│   ├── putaway/
│   ├── storage_operations/
│   ├── reservations/
│   ├── allocations/
│   ├── picking/
│   ├── packing/
│   ├── dispatch/
│   ├── transfers/
│   ├── batches/
│   ├── serials/
│   ├── expiry/
│   ├── measurements/
│   ├── ownership/
│   ├── custody/
│   ├── quality/
│   ├── recalls/
│   ├── returns/
│   ├── consumption/
│   ├── production_stock/
│   ├── composition/
│   ├── containers/
│   ├── counting/
│   ├── adjustments/
│   ├── losses/
│   ├── disposition/
│   ├── replenishment/
│   ├── planning/
│   ├── valuation/
│   ├── cost_layers/
│   ├── landed_cost/
│   ├── subsequent_measurement/
│   ├── financial_integration/
│   ├── reconciliation/
│   ├── integration/
│   ├── traceability/
│   ├── identification/
│   ├── observations/
│   ├── storage_constraints/
│   ├── commodity_stock/
│   ├── agricultural_stock/
│   ├── performance/
│   ├── intelligence/
│   ├── document_binding/
│   ├── security/
│   ├── privacy/
│   ├── concurrency/
│   ├── idempotency/
│   ├── offline/
│   ├── distributed/
│   ├── federation/
│   ├── recovery/
│   ├── events/
│   ├── storage/
│   ├── queries/
│   ├── portability/
│   ├── migration/
│   ├── compatibility/
│   └── workloads/
│
├── tests/
├── benches/
└── examples/
```

The structure contains 70 proposed source subsystem directories, with further nested directories and implementation files.

They represent logical responsibilities. During detailed design, overlapping bindings and unnecessary files must be consolidated rather than mechanically created.

### PART LXXVII — Implementation roadmap

### 113\. Dependency-first implementation

| Phase | Required work                                      |
| ----- | -------------------------------------------------- |
| 1     | Complete repository-wide discovery                 |
| 2     | Reconcile root AGENTS and applicable ADRs          |
| 3     | Trace existing Assets inventory consumers          |
| 4     | Identify existing valuation and NRV algorithms     |
| 5     | Freeze responsibility boundaries                   |
| 6     | Establish canonical foundations                    |
| 7     | Establish exact quantity contracts                 |
| 8     | Implement inventory identities                     |
| 9     | Implement warehouses and locations                 |
| 10    | Implement stock positions and movements            |
| 11    | Implement receiving and putaway                    |
| 12    | Implement reservations and allocations             |
| 13    | Implement picking, packing and dispatch            |
| 14    | Implement transfers                                |
| 15    | Implement batches, serials and expiry              |
| 16    | Implement ownership and custody                    |
| 17    | Implement quality and recall restrictions          |
| 18    | Implement returns and consumption                  |
| 19    | Implement production stock integration             |
| 20    | Implement stock counting and adjustments           |
| 21    | Implement replenishment and planning               |
| 22    | Migrate authoritative valuation functionality      |
| 23    | Implement cost layers and valuation reconciliation |
| 24    | Integrate Costing and Accounting                   |
| 25    | Integrate Catalogue, Procurement and Sales         |
| 26    | Integrate Transport and Manufacturing              |
| 27    | Integrate Documents and Multimodal                 |
| 28    | Integrate Security and access control              |
| 29    | Verify concurrency and idempotency                 |
| 30    | Establish offline and distributed operations       |
| 31    | Establish federation and recovery                  |
| 32    | Complete legacy compatibility and migration        |
| 33    | Complete interoperability and portability          |
| 34    | Complete independent conformance verification      |
| 35    | Complete scalability and production assessment     |

### PART LXXVIII — D4 readiness

### 114\. Design freeze requirements

### D4 design readiness checklist

0/17

Complete repository discovery

Applicable AGENTS and ADRs reconciled

Existing Assets inventory consumers identified

Valuation algorithm ownership resolved

Exact quantity contract established

Canonical stock model completed

Movement and reservation invariants frozen

Cross-domain dependency contracts reconciled

Financial recognition contract verified

Security integration contract verified

Document integration contract verified

Offline and concurrency contracts completed

Every implementation file independently documented

Machine-readable contracts validated

Migration and recovery designs completed

Acceptance criteria mapped to requirements

Outstanding architectural conflicts resolved

Manual verification checklist. Checking an item does not independently certify repository readiness.

D4 readiness must be established through completed normative contracts and repository evidence, not the length of the master design document.

### PART LXXIX — Final repository assessment

### 115\. Verification status

| Requirement                              | Status                     |
| ---------------------------------------- | -------------------------- |
| Repository accessed                      | Verified                   |
| Inspection commit identified             | Verified                   |
| Inventory directory checked              | Verified                   |
| Independent Inventory crate              | Missing at queried path    |
| Complete workspace manifest              | Inspected                  |
| Existing Assets inventory source         | Fully inspected            |
| Existing valuation tests                 | Read, not executed         |
| Assets module declarations               | Inspected                  |
| Costing module declarations              | Inspected                  |
| Cost accounting calculation declarations | Inspected                  |
| Ledger Core module declarations          | Inspected                  |
| Common monetary type                     | Verified                   |
| Existing valuation weaknesses            | Identified                 |
| Comprehensive repository-wide discovery  | Outstanding                |
| Proposed Inventory architecture          | Specified                  |
| Inventory document coverage              | Specified                  |
| Legacy valuation migration strategy      | Proposed                   |
| Individual per-file design documents     | Outstanding                |
| Cross-crate contract reconciliation      | Outstanding                |
| Unpublished Security interfaces          | Not independently verified |
| Implementation                           | Not performed              |
| Compilation and testing                  | Not performed              |
| D4 certification                         | Outstanding                |

### 116\. Ultimate architectural position

Households

Retail

Wholesale

Manufacturing

Agriculture

Transport

Healthcare

Government

Organisations

Catalogue

Authoritative product definitions

### VIMBAI INVENTORY

Universal physical stock infrastructure

Quantities · Movements · Warehouses · Reservations · Cost layers · Traceability

Procurement

Sales

Manufacturing

Transport

Assets

Costing

Documents

Compliance

Intelligence

Application orchestration

Accounting

Ledger Core

Authoritative financial truth

### 117\. Final architectural recommendation

Vimbai should establish Inventory as an independent domain because physical stock management is substantially broader than the existing inventory valuation calculation inside Assets.

The most important implementation decision is to extract and strengthen existing inventory functionality rather than build a competing implementation.

Inventory shall answer what exists, how much exists, where it exists, who owns it, what condition it is in, how it moved and what operational cost evidence is associated with it.

Accounting shall determine its financial treatment.

Ledger Core shall preserve authoritative financial truth.

This design incorporates the previously discussed comprehensive document architecture, Catalogue, Transport, encrypted Books, Multimodal and OCR+, Vimbai Intelligence, continuous accounting, security, concurrency, resilience, offline operation, federation and independent engineering documentation.

Repository inspection was targeted at commit `334d4cda4484029fcb7ffbea7570813c8f456b80`. The proposed package name, new subsystem boundaries and migration strategy are architectural decisions requiring final reconciliation. No repository files have been modified, and the individual supporting documents listed above have not yet been separately authored.

Vimbai Inventory should enable a household managing a few groceries and a multinational organisation managing millions of stock items to use the same underlying architecture without compromising quantity correctness, financial integrity, security or sovereignty.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 090 implementation handoff reconciliation.** Distinguish physical returned custody, quarantine, saleable stock restoration and original issue correction. See [operation contracts](../../../../review/BATCH-090-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-090-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 089 implementation handoff reconciliation.** Only one authorized atomic Inventory issue consumes qualified stock after separate fulfilment. See [operation contracts](../../../../review/BATCH-089-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-089-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 071 implementation handoff reconciliation.** Physical custody and beneficial ownership are independently qualified; owned asset valuation must exclude stock solely in custody. See [operation contracts](../../../../review/BATCH-071-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-071-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 069 implementation handoff reconciliation.** Keep material reservation, physical issue, received finished goods and WIP allocation equivalents distinct. See [operation contracts](../../../../review/BATCH-069-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-069-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 064 implementation handoff reconciliation.** Keep physical quantities and valuation revisions independent; model receipt-to-issue lineage rather than reassigning units by current stock count. See [operation contracts](../../../../review/BATCH-064-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-064-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 061 implementation handoff reconciliation.** Late receipt or stock facts remain independent of Accounting period assignment, and closed fiscal periods do not rewrite effective stock observations. See [operation contracts](../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** No quantity restoration or physical return may be inferred from chargeback, dispute outcome or customer refund evidence. See [operation contracts](../../../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** Hold reduces available stock without changing physical. Issue atomically consumes held and physical; cancellation releases only unissued held quantity. See [operation contracts](../../../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** Authorize relocation within an existing Book and move source-to-transit and transit-to-destination under the same Inventory authority. Source reservations do not lower physical stock and carrier tracking does not consume custody. See [operation contracts](../../../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** Freeze comparable expected coverage, isolate quarantine and apply an approved relative variance to the revalidated live balance. Do not overwrite later legitimate movements with historic absolute count. See [operation contracts](../../../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** Count physical and inspected quantities independently; quarantine never becomes saleable or match-eligible from receipt alone. See [operation contracts](../../../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Separate physical intake, quarantine, saleable restock, scrap and supplier dispatch; a note or refund cannot imply stock movement. See [operation contracts](../../../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** Retain independently accepted historical movements and exact layer IDs. Restore never replays a sale to reconstruct stock; missing history remains an explicit gap. See [operation contracts](../../../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Operational close reads qualified exact stock movements by cutoff. Counts, adjustments, saleable returns, quarantines and spoilage are separately evidenced; no adjustment or posting from a discrepancy alone. See [operation contracts](../../../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 044 implementation handoff reconciliation.** Enable stock adoption only once one qualified scope/writer and exact allocation proof exist. The pinned target Inventory is not a registered standalone crate; no second stock writer. Separate exact draft quantities from owner results and financial recognition. See [operation contracts](../../../../review/BATCH-044-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-044-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 043 compatibility and cutover reconciliation.** Retain serial, lot, physical count, ownership and custody plus original receipt history through any approved successor-store cut. No candidate may become a second writer. The target Inventory design does not imply a registered standalone implementation at the pin. [Implementation gates](../../../../review/BATCH-043-IMPLEMENTATION-GATES.md) · [Synthetic verification contracts](../../../../review/BATCH-043-ACCEPTANCE-INDEX.md). The existing text remains intact. No runtime check was run.

**Batch 113 reconciliation.** Distinguish receipt-qualified stock, returned custody, restock and cost recovery; POS reconciliation compatibility is not stock verification. See [depth review](../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md).

**Batch 114 reconciliation.** Quarantined/unverified acquisition is not a sellable lot, qualified cost basis or title proof. See [depth review](../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md).


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/inventory/INVENTORY-DESIGN.md:1145](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L1145).

Observed source: Pinned master declares the inventory quality/condition boundary. Archived historical addendum describes ordinary stock receipt, separately held/disposition quantity, and inventory valuation ownership; historical counts and prior readiness statements do not describe current completion.

Required boundary: An ordinary stationery stock observation retains exact lot-and-owner reference, reported condition, independently accepted receipt and separately qualified valuation references. Partial report history cannot qualify a complete stock or financial result; no live inventory, custody or ledger action from the documentary design.

**File-specific proposed acceptance (NotRun):** Synthetic stationery consignment reports ten units present; independent qualified receipt covers seven, and three reported held. Reader displays ten observed, seven accepted, three held, and valuation unresolved if source value evidence absent. Existing source history and stock/ledger effects remain unchanged.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the planned stock movement, custody, reservation, count and availability authority. The pinned directory contains designs, not an active Inventory Rust implementation.

## Does not own

This file does not own catalogue definitions, financial valuation policy, customer refunds, external payment settlement, or ledger posting.

## Invariants

Revision 62 source observation at 2187ba166dcc (blob 93104efb1ca784effd85c28ae0f28ac6eb5c5ebc): Pinned master describes procurement and Manufacturing inputs separately.

Proposed qualified behavior: Store issue and receipt at original owner with accepted classifications and cut; purchase and work orders never mutate stock directly.

Revision 61 source observation at 2187ba166dcc (blob 93104efb1ca784effd85c28ae0f28ac6eb5c5ebc): The pinned directory has detailed design documents and no Cargo manifest; the master names planned source paths.

Proposed qualified behavior: Separate physical on hand, rights and saleable classifications with exact quantities and versioned evidence. Inventory doesn't post money, issue invoices, or settle payments.

Revision 47 source observation at 2187ba166dcc (blob 93104efb1ca784effd85c28ae0f28ac6eb5c5ebc): No Inventory crate manifest/source in this directory at the pin.

Proposed protected behavior: Reserve against available then consume against scoped lot; prevent double release, negative inputs and silent cross-location merge.

Revision 32 source observation at 2187ba166dcc (blob 93104efb1ca784effd85c28ae0f28ac6eb5c5ebc): The pinned design preserves Inventory as the authority over quantities; Logistics/Transport status is not a warehouse acceptance.

Proposed protected behavior: Verify recipient, lot/location/unit, exact accepted quantity and current inventory version before durable issue or receipt. Receipt may be saleable or quarantined. Carrier loss/damage reports do not automatically change owned quantity or create a journal.

Revision 31 source observation at 2187ba166dcc (blob 93104efb1ca784effd85c28ae0f28ac6eb5c5ebc): The Inventory owning design is ahead of native implementation at the pinned tree.

Proposed protected behavior: Represent dispatched, arrived, accepted, quarantined and returned separately. Only accepted quantities at the approved lot/location and exact unit can qualify for ordinary matching. Track replacement and credits against original accepted receipt without double counting.

Revision 30 source observation at 2187ba166dcc (blob 93104efb1ca784effd85c28ae0f28ac6eb5c5ebc): The owning Inventory design is distinct from the pinned legacy financial and costing modules.

Proposed protected behavior: A reservation changes availability, not quantity. Issue once against exact lot/unit and expected version. Inventory independently accepts produced quantities and disposition, including quarantine and scrap; work-order completion or finance valuation cannot bypass stock acceptance.

Reservation changes eligible availability without moving physical stock. An issue consumes exact approved source layers; commercial capture and till sync do not prove movements.

## Integration

```text
qualified product and planned stock command
   ↓
Inventory movement, location and lot authority
   ↓
Costing, Accounting and authorized Book projection
```

## Scalability

No semantic limit is imposed on valid stock, locations or movement history. Apply explicit page/work budgets without calling an incomplete count final.

## Determinism

Freeze unit, scope, cut, source lot ordering and operation identity. Physical issue selection and valuation policy are separate, each with deterministic recorded inputs.

## Resource safety

Bound batch work and staging, use Safe Rust with native concurrency, release reservations through their owner and never bypass the scoped write fence.

## Errors

Hold stale counts, incomplete tracking and unknown outcomes. Reject impossible dimensional conversions and over-issues; duplicate key with conflicting payload has no new effect.

## Serialization

Encode scoped order or job identities, exact quantities and units, source versions and independent owner receipts.

Encode scoped item/location/owner and source identity, exact units and cut; keep physical, commercial and financial effect classes distinct.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Protected representation: Keep custody, quantity effect and valuation independent, and conserve quantities across split package, transit, return and quarantine states.

Protected representation: Preserve site, lot, unit, accepted/held/rejected quantities, revision and acceptance receipt by scoped owner.

Protected representation: Keep stable stock IDs, lot, location, unit, accepted condition and committed movement receipts.

Preserve exact quantity and unit, stable lot/location IDs, source operation and movement revision. Store money and valuation policy as referenced evidence, not guessed from quantity.

## Testing

Proposed acceptance IDs PMX01, PMX08, PMX10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs STX01, STX02, STX03, STX09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OS02, OS03, OS04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs LT01, LT02, LT04, LT13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs PO01, PO02, PO03, PO06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs MF01, MF02, MF03, MF05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed tests ST01–ST15 are in the current Books acceptance suite. Verify counts, movement IDs, edition and receipts with independent readers; require zero effects on refusal.


---



---

### Revision 18: stock effects, returns and cost handoff

At the pinned repository revision, dedicated Inventory, Catalogue and Sales directories contain design documents but no Rust sources. The existing POS inventory sync returns a count with recorded false; its inventory-reconciliation helper produces a compatibility answer without checking a stock ledger. The existing Assets valuation helper uses floating-point inputs and is not the Inventory movement owner. Keep these existing APIs; never bridge their status directly to posted stock.

**Movement command.** Bind Book, authoritative owning subject and custody status, SKU/version, location, stock state, exact quantity/unit, eligible lot or serial, original operation ID, immutable payload digest and expected movement/reservation revision. The store writes movement, spent reservation/remainder and owner receipt in one scoped transaction. For equivalent retry return the original receipt to an authorized reader. Conflicting payload or revision has no new effect. Unknown reply requires lookup using the original ID. Keep quantity arithmetic exact under the unit rules; no float fallback or assumed unit conversion.

| Step | Commit or handoff | Check |
|---|---|---|
| Capture and reserve | Capture is inert. Reservation binds location, state, eligible quantity and expiration policy; change available count only. | Competing requests may not reserve the same eligible remainder. Expiry releases only the unissued remainder. |
| Issue and receive | Authorized issue names precise source allocations and records custody transition. Receive separately; distinguish saleable, in transit, quarantined, and supplier-owned. | A partial transfer cannot claim delivery of missing units, and quarantine cannot become saleable implicitly. |
| Compute cost | Costing consumes a verified issue receipt and a versioned eligible valuation policy using original layers/units and exact Money. | Stable approved FIFO order is acquisition/canonical sequence plus stable ID; ties cannot depend on query return order. Costing does not pick physical custody or post. |
| Return and inspect | Authorized return points to exact original issue identifiers; review received units and disposition independently from commercial refund. | No over-return. Quarantine is not saleable. Recover only eligible cost tied to the original issue or a separately approved valuation decision. |
| Post and report | Accounting selects treatment; qualified ledger receipts separately prove revenue, cost and reversals. Reporting uses a comparable cut and evidence from both sides. | Missing posted cost gives incomplete margin, not zero. Preserve issued edition across later changes. |

When supplier costs change after an issue, retain original allocations and split the exact correction between eligible recognized cost and existing inventory under the approved basis. Do not change quantity to explain a valuation correction. When owners cannot commit jointly, persist only each confirmed step and resume at first unproven owner boundary with original keys. An approved credit identifies a new commercial effect; an outside refund is confirmed and applied independently. Vimbai does not send funds.


### Revision 61: stock receipt, reservation and movement protocol

The contracts for named operational modules below the planned source tree are not Rust implementations. Keep the existing Assets valuation and Accounting compatibility endpoints available. Inventory must not become a second financial ledger or move funds.

#### Typed authority

PositionKey comprises Book, item, warehouse/location, legal owner, custodian, lot/serial and condition classification. PositionCut binds a snapshot revision, writer generation, exact native quantity and versioned unit/packaging reference plus source coverage. Disposition is a proof-backed classification, not a number; damage and quarantine can overlap and must not be subtracted twice. Expected stock and in-transit stock are not destination availability. Legal ownership, consignment terms and physical custody stay distinct. MovementCommand binds original operation ID/digest, action kind, actor's authorized scope, expected position revision and explicit terms. MovementReceipt records original command, exact transitions and qualified owner-controlled receipt. Financial recognition, payable approval, actual payment and Ledger receipts remain separate.

#### Commit and recover

1. Stage a receipt from immutable supplier/shipment/order evidence, without assuming transport arrival is accepted. Validate complete pages, scope, packaging and exact counts. Record accepted saleable, quarantine, rejected and unreceived quantities separately. In the 12-ordered example, 10 observed with 1 quarantined yields 9 available and 2 still expected. A receipt cannot create a paid invoice.
2. Reservation uses committed available quantity intersected with owned/authorized rights and valid lot condition. Use native Safe Rust and durable conditional updates at the authoritative store to guard competing writers. Two concurrent requests for 7 of 10 cannot both succeed in full. Ordered exact holds and release/expiry transitions may not mutate completed issues; picking revalidates quarantine and recall at effect time. Keep dependency network calls outside mutation locks.
3. A transfer releases exact amounts from the source into transit once; an authorized destination consumes transit once and separately classifies saleable, quarantined, rejected or unresolved units. Preserve incomplete disposition, not synthetic balancing. Physical transfer doesn't prove title or financial recognition. For a lost response, hold Unknown until original scoped operation lookup. Same key and digest returns the original movement receipt; changed digest conflicts. Scope or consent revocation blocks release before a new operational effect.
4. Blind counts seal original expected cut before observations. Approve signed difference only after reconciling intervening movements and authorization. Example: observe 8 versus 10, then receive 3 eligible units. Approved -2 takes 13 to 11, not 8, and no automated cost or Ledger adjustment occurs. Returns reference original issue and quantity; damaged goods stay restricted, and customer credit or refund require separate owner decisions and payment evidence.
5. Pin cost layers by source line and original consumption. A supplier USD 5 correction split across 4 sold and 6 retained units may propose USD 2 consumed and USD 3 retained under matching evidence; never change recognized historic quantities or manufacture a journal. Reconcile migration by exact unit, immutable identity, role and lineage, not equal totals. A missing mapping fails cutover and preserves prior authority.

Use checked arithmetic, explicit resource budgets and bounded page cursors tied to owner cutoff and scope; incomplete views never masquerade as complete. The STX scenarios remain **NotRun**. Required evidence includes full source/condition cuts, original owner receipts, no duplicate effects, and no disclosure when scope is stale. Tests against existing compatibility crates do not certify these planned modules.


#### Revision 87: Owned inventory, exact layers and reconciliation with Accounting

**Status:** planned; IC87 cases NotRun. The Inventory crate is design-only at this pin.

- Identify Book, economic owner, custody, lot, layer, value basis, native units, currency, authority, source and original operation digest at separate boundaries. Physical custody and ownership are not interchangeable: five owned and five supplier-consigned lots total ten physical, not ten owned. A confirmed ownership movement requires independent evidence at precise scope. Receiving isn't posting. Manufacturing admission of eight with seven qualified receipts leaves one outstanding; preserve original owner relationship at migration.
- For FIFO under approved policy, exact layers 5×2 and 5×3 with 6 consumed give value 13 and 4 remaining worth 12. Later return restores qualified original consumed layers at original valuation basis, not current displayed price. Atomically commit expected revisions, physical effect and original outcome when within one owner; across owner boundaries persist recoverable correlation and verified receipts. Unknown outcome queries original operation. Maintain stable deterministic lot order and native quantity and amount conservation, with explicit authorized residual policy.
- Landed costs require unique qualified actual components and complete material evidence. Missing required duty makes subtotal incomplete, not final. Policy and approved basis drive subsequent write-down and capped reversal; $100→70 then favorable estimate above 100 does not automatically allow newly recognizing $40 or posting anything. Keep loss and recovery facts, observed cash and verified accounting separate. Historical cut is immutable; after close append authorized adjustments linked to original independently.
- Stage migration and compare exact owner, lot, cost source and effect relationships; matching totals are not adequate. Restrict raw costing/contract evidence independent of authorized aggregate views. Test synthetic concurrency, missing data and recovery before enabling implementation writes.

### Rev160: Inventory file-level implementation readiness

The pinned map contains 1,329 Rust paths. This overlay adds the remaining 1,081 colocated contracts and preserves original source and design content. [Acceptance and compatibility](INVENTORY-ACCEPTANCE-160.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.

## As built, 2026-12-27

Only a first part exists, so that the units crate has a real user: items, the unit each is kept in, its packages, what came in, what
went out, and taking a mistake back. The pages of those files begin with what was built. Everything else in this design follows in
phase P23 of the [roadmap](../../../../docs/ROADMAP.md).

- One place for each Book. Warehouses, batches, serial numbers and reservations do not exist yet.
- No money. A movement does not post to the ledger, and a sale at the till or an invoice does not take stock down yet.
- `stock-adjustments` in accounting still records what a count is worth in money, apart from this register.
