<!-- Src International interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `customs_reference.rs`, `destination_jurisdiction.rs`, `foreign_currency_reference.rs`, `freight_reference.rs`, `import_duty_reference.rs`, `insurance_reference.rs`, `international_purchase.rs`, `landed_cost_evidence.rs`, `origin_jurisdiction.rs`, `reconciliation.rs`, `trade_finance_reference.rs`, `trade_terms_reference.rs`. The pinned owner design declares `src/international/mod.rs` at line 1026.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `customs_reference.rs`, `destination_jurisdiction.rs`, `foreign_currency_reference.rs`, `freight_reference.rs`, `import_duty_reference.rs`, `insurance_reference.rs`, `international_purchase.rs`, `landed_cost_evidence.rs`, `origin_jurisdiction.rs`, `reconciliation.rs`, `trade_finance_reference.rs`, `trade_terms_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `customs_reference.rs`, `destination_jurisdiction.rs`, `foreign_currency_reference.rs`, `freight_reference.rs`, `import_duty_reference.rs`, `insurance_reference.rs`, `international_purchase.rs`, `landed_cost_evidence.rs`, `origin_jurisdiction.rs`, `reconciliation.rs`, `trade_finance_reference.rs`, `trade_terms_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified trade and currency authorities
   ↓
Src International interface composition
   ↓
international purchase and documentation reviewers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by qualified line, jurisdiction and effective edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for shipment/line, jurisdiction, exact currency and outcome kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Separate entities, currencies and consideration. Cross-Book counterpart record for same nominal amount in a different currency does not reconcile without verified identity and conversion. Barter has two distinct accepted legs; neither valuation nor one leg implies reciprocal fulfilment. Approved import documents are not settlement. For this module, compare closure over `customs_reference.rs`, `destination_jurisdiction.rs`, `foreign_currency_reference.rs`, `freight_reference.rs`, `import_duty_reference.rs`, `insurance_reference.rs`, `international_purchase.rs`, `landed_cost_evidence.rs`, `origin_jurisdiction.rs`, `reconciliation.rs`, `trade_finance_reference.rs`, `trade_terms_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
