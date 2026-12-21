<!-- Src International interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compliance_evidence.rs`, `currency_reference.rs`, `destination_reference.rs`, `exchange_rate_reference.rs`, `landed_cost_reference.rs`, `origin_reference.rs`, `shipping_document_reference.rs`. The pinned owner design declares `src/international/mod.rs` at line 1705.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Disputed, claimed, approved, received and settled are independent. Assess data, not legal status or live commercial consequences. Metrics use complete authorized scope and do not reveal bid/claim information outside intended audience. Expose the mapped child interfaces: `compliance_evidence.rs`, `cross_border_supplier.rs`, `currency_reference.rs`, `customs_reference.rs`, `destination_reference.rs`, `exchange_rate_reference.rs`, `export_requirements.rs`, `import_requirements.rs`, `insurance_reference.rs`, `international_purchase.rs`, `jurisdiction_reference.rs`, `landed_cost_reference.rs`, `licence_reference.rs`, `origin_certificate_reference.rs`, `origin_reference.rs`, `shipping_document_reference.rs`, `trade_finance_reference.rs`, `trade_restrictions_reference.rs`, `trade_terms_reference.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `compliance_evidence.rs`, `currency_reference.rs`, `destination_reference.rs`, `exchange_rate_reference.rs`, `landed_cost_reference.rs`, `origin_reference.rs`, `shipping_document_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified purchase, supplier and dispute records
   ↓
Src International interface composition
   ↓
reviewable procurement performance and case views
~~~

# Scalability

No semantic limit is imposed on eligible international module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `DisputeUnreviewed`, `SourceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `Scope`, `Period`, `PolicyEdition`, `MetricBasis`, `Currency`, `Coverage`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Supplier performance sees 10 dispatches but only seven confirmed receipts; receipt completion uses its own denominator and evidence. A risk signal cannot suspend or award a supplier. For this module, compare closure over `compliance_evidence.rs`, `currency_reference.rs`, `destination_reference.rs`, `exchange_rate_reference.rs`, `landed_cost_reference.rs`, `origin_reference.rs`, `shipping_document_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
