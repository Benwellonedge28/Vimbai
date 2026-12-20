<!-- Src Performance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `batch_processing.rs`, `bounded_processing.rs`, `cache_contract.rs`, `catalogue_lookup_contract.rs`, `customer_search_contract.rs`, `incremental_projections.rs`, `large_basket_processing.rs`, `large_order_processing.rs`, `performance_profile.rs`, `resource_budget.rs`, `streaming_queries.rs`. The pinned owner design declares `src/performance/mod.rs` at line 2756.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `batch_processing.rs`, `bounded_processing.rs`, `cache_contract.rs`, `catalogue_lookup_contract.rs`, `customer_search_contract.rs`, `incremental_projections.rs`, `large_basket_processing.rs`, `large_order_processing.rs`, `performance_profile.rs`, `resource_budget.rs`, `streaming_queries.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `batch_processing.rs`, `bounded_processing.rs`, `cache_contract.rs`, `catalogue_lookup_contract.rs`, `customer_search_contract.rs`, `incremental_projections.rs`, `large_basket_processing.rs`, `large_order_processing.rs`, `performance_profile.rs`, `resource_budget.rs`, `streaming_queries.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized large workloads and stable owner references
   ↓
Src Performance interface composition
   ↓
Sales batch, streaming and projection readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by snapshot, stable key and callback receipts. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for authorized operation, watermark, resource budget and partial outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Bounded but complete batch. Process large basket/order with declared work budget and stop after first checkpoint. Resume eligible snapshot at original scoped cursor; no lost or duplicate lines, and unprocessed remainder is visible rather than silently truncated. For this module, compare closure over `batch_processing.rs`, `bounded_processing.rs`, `cache_contract.rs`, `catalogue_lookup_contract.rs`, `customer_search_contract.rs`, `incremental_projections.rs`, `large_basket_processing.rs`, `large_order_processing.rs`, `performance_profile.rs`, `resource_budget.rs`, `streaming_queries.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
