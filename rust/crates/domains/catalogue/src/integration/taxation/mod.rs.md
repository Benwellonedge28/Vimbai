# Ownership

This file owns the integration / taxation module surface contract for Catalogue `integration/taxation`. The planned target `src/integration/taxation/mod.rs` appears in the [pinned master](../../../CATALOGUE-DESIGN.md) at source line 1989.

Exact planned placement: [pinned master](../../../CATALOGUE-DESIGN.md) at source line 1989; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants.

# Invariants

Require explicit owner boundaries: Inventory for stock, Procurement for orders, Taxation for qualified rules, Documents for artifacts, Accounting for recognition, Ledger Services for durable posting. Catalogue lifecycle approval cannot confer Book access or execute an external action. Expose these mapped children: `exemption_reference.rs`, `tax_category_reference.rs`, `tax_result_binding.rs`, `tax_treatment_reference.rs`. Module load is inert and cannot alter stock, offer or approval.

Reconciliation rule: The facade exposes the supplied exemption, category, result and treatment references as opaque distinct versioned metadata; a category label is not a tax determination. Direct child contracts: `exemption_reference.rs`, `tax_category_reference.rs`, `tax_result_binding.rs`, `tax_treatment_reference.rs`.

# Integration

```text
qualified component owners and current scoped publication authority
   ↓
integration / taxation module surface
   ↓
approved catalogue interfaces and evidence review
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible integration / taxation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnerEvidenceMissing`, `ScopeDenied`, `DisclosureUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `OwnerRef`, `OfferingId`, `Edition`, `AuthorityRef`, `EventId`, `DocumentRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic paper listing has category C2 and treatment reference T1, exemption and result absent; read returns C2 and T1, with both absent fields unchanged and no calculation.

Apply [Q](../../../CATALOGUE-ACCEPTANCE-160.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
