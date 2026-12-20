<!-- Src International interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compliance_evidence.rs`, `currency_reference.rs`, `customs_reference.rs`, `destination_reference.rs`, `exchange_rate_reference.rs`, `export_sale.rs`, `insurance_reference.rs`, `jurisdiction_reference.rs`, `origin_certificate_reference.rs`, `origin_reference.rs`, `shipping_document_reference.rs`, `tax_result_reference.rs`, `trade_finance_reference.rs`, `trade_restriction_reference.rs`, `trade_terms_reference.rs`. The pinned owner design declares `src/international/mod.rs` at line 1543.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `compliance_evidence.rs`, `cross_border_customer.rs`, `currency_reference.rs`, `customs_reference.rs`, `destination_reference.rs`, `exchange_rate_reference.rs`, `export_licence_reference.rs`, `export_sale.rs`, `insurance_reference.rs`, `jurisdiction_reference.rs`, `origin_certificate_reference.rs`, `origin_reference.rs`, `shipping_document_reference.rs`, `tax_result_reference.rs`, `trade_finance_reference.rs`, `trade_restriction_reference.rs`, `trade_terms_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `compliance_evidence.rs`, `currency_reference.rs`, `customs_reference.rs`, `destination_reference.rs`, `exchange_rate_reference.rs`, `export_sale.rs`, `insurance_reference.rs`, `jurisdiction_reference.rs`, `origin_certificate_reference.rs`, `origin_reference.rs`, `shipping_document_reference.rs`, `tax_result_reference.rs`, `trade_finance_reference.rs`, `trade_restriction_reference.rs`, `trade_terms_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified border, taxation and commercial evidence owners
   ↓
Src International interface composition
   ↓
restricted international order readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by jurisdiction scope and authority effective edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for jurisdiction/version, qualified refs, exact currencies and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Intercompany and nonmonetary scope. Create separate reciprocal sale and purchase evidence of the same nominal amount but in incompatible currencies; reconcile no payable or settlement until qualified matching exists. Represent USD cash and measured commodity consideration separately; a valuation alone proves neither transfer nor recognition. For this module, compare closure over `compliance_evidence.rs`, `currency_reference.rs`, `customs_reference.rs`, `destination_reference.rs`, `exchange_rate_reference.rs`, `export_sale.rs`, `insurance_reference.rs`, `jurisdiction_reference.rs`, `origin_certificate_reference.rs`, `origin_reference.rs`, `shipping_document_reference.rs`, `tax_result_reference.rs`, `trade_finance_reference.rs`, `trade_restriction_reference.rs`, `trade_terms_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
