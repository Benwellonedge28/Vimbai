<!-- Src Taxation Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `import_tax_reference.rs`, `jurisdiction_reference.rs`, `non_recoverable_tax_reference.rs`, `reconciliation.rs`, `recoverable_tax_reference.rs`, `reverse_charge_reference.rs`, `tax_adjustment_reference.rs`, `tax_classification_reference.rs`, `tax_context.rs`, `tax_invoice_evidence.rs`, `withholding_tax_reference.rs`. The pinned owner design declares `src/taxation_integration/mod.rs` at line 1751.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `import_tax_reference.rs`, `jurisdiction_reference.rs`, `non_recoverable_tax_reference.rs`, `reconciliation.rs`, `recoverable_tax_reference.rs`, `reverse_charge_reference.rs`, `tax_adjustment_reference.rs`, `tax_classification_reference.rs`, `tax_context.rs`, `tax_invoice_evidence.rs`, `withholding_tax_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `import_tax_reference.rs`, `jurisdiction_reference.rs`, `non_recoverable_tax_reference.rs`, `reconciliation.rs`, `recoverable_tax_reference.rs`, `reverse_charge_reference.rs`, `tax_adjustment_reference.rs`, `tax_classification_reference.rs`, `tax_context.rs`, `tax_invoice_evidence.rs`, `withholding_tax_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized tax facts and Taxation owner receipts
   ↓
Src Taxation Integration interface composition
   ↓
purchase, Costing and Accounting evidence
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by Taxation scope and approved edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for jurisdiction, currency, exact tax result, issue/effective date and authority. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Independent tax and evidence scope. Receive qualifying source invoice but missing tax decision and unqualified recycled-content statement. Keep tax and environmental dispositions unknown. Verify a document digest but wrong supplier scope; deny binding despite byte integrity and do not expose unrelated documents. For this module, compare closure over `import_tax_reference.rs`, `jurisdiction_reference.rs`, `non_recoverable_tax_reference.rs`, `reconciliation.rs`, `recoverable_tax_reference.rs`, `reverse_charge_reference.rs`, `tax_adjustment_reference.rs`, `tax_classification_reference.rs`, `tax_context.rs`, `tax_invoice_evidence.rs`, `withholding_tax_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
