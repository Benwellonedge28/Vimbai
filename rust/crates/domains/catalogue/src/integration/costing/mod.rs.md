<!-- Src Integration Costing composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `contribution_result_binding.rs`, `cost_reference.rs`, `cost_snapshot_binding.rs`, `profitability_result_binding.rs`. The pinned owner design declares `src/integration/costing/mod.rs` at line 1982.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants.

# Invariants

Require explicit owner boundaries: Inventory for stock, Procurement for orders, Taxation for qualified rules, Documents for artifacts, Accounting for recognition, Ledger Services for durable posting. Catalogue lifecycle approval cannot confer Book access or execute an external action. Expose these mapped children: `contribution_result_binding.rs`, `cost_reference.rs`, `cost_snapshot_binding.rs`, `profitability_result_binding.rs`. Module load is inert and cannot alter stock, offer or approval. Preserve child authority for `contribution_result_binding.rs`, `cost_reference.rs`, `cost_snapshot_binding.rs`, `profitability_result_binding.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
qualified component owners and current scoped publication authority
   ↓
Src Integration Costing composition contract
   ↓
approved catalogue interfaces and evidence review
~~~

# Scalability

No semantic limit is imposed on eligible integration / costing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnerEvidenceMissing`, `ScopeDenied`, `DisclosureUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `OwnerRef`, `OfferingId`, `Edition`, `AuthorityRef`, `EventId`, `DocumentRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A product publication event arrives twice and a stale cached permission is revoked. Accept one known Catalogue edition event only; no new stock, bill, source content disclosure or ledger effect. Independently exercise the boundary with `contribution_result_binding.rs`, `cost_reference.rs`, `cost_snapshot_binding.rs`, `profitability_result_binding.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
