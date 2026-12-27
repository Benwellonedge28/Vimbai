# items/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the one file that exists here.

<!-- Src Items interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `catalogue_reference.rs`, `inventory_item.rs`, `item_configuration.rs`, `item_registry.rs`, `item_revision.rs`, `stock_classification.rs`, `stock_identity.rs`. The pinned owner design declares `src/items/mod.rs` at line 491.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Product identity, stock item, lot/serial, warehouse, custody, legal ownership and amount are independently qualified. A printed barcode or equal label cannot create stock, grant permission or link Books. Preserve stable scoped IDs across revisions. Expose these mapped children: `catalogue_reference.rs`, `characteristics/`, `inventory_item.rs`, `item_configuration.rs`, `item_registry.rs`, `item_revision.rs`, `lifecycle/`, `stock_classification.rs`, `stock_identity.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `catalogue_reference.rs`, `inventory_item.rs`, `item_configuration.rs`, `item_registry.rs`, `item_revision.rs`, `stock_classification.rs`, `stock_identity.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified Catalogue identity and scoped warehouse evidence
   ↓
Src Items interface composition
   ↓
Inventory item and location registry
~~~

# Scalability

No semantic limit is imposed on eligible items module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IdentityAmbiguous`, `LocationUnqualified`, `OwnerMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BookId`, `StockItemId`, `CatalogueRef`, `LocationId`, `ContainerId`, `OwnerId`, `Revision`, `EffectiveInterval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Same barcode under two authorized catalogue editions and scopes must not merge two stock records. A warehouse rename preserves original location identity and past movements. For this module, compare closure over `catalogue_reference.rs`, `inventory_item.rs`, `item_configuration.rs`, `item_registry.rs`, `item_revision.rs`, `stock_classification.rs`, `stock_identity.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
