<!-- Tax Result Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the tax result binding contract for Catalogue `integration/taxation`. The pinned owner design declares `src/integration/taxation/tax_result_binding.rs` at line 1993.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants.

# Invariants

Require explicit owner boundaries: Inventory for stock, Procurement for orders, Taxation for qualified rules, Documents for artifacts, Accounting for recognition, Ledger Services for durable posting. Catalogue lifecycle approval cannot confer Book access or execute an external action. Carry tax result binding as an explicit typed record of the integration / taxation boundary, retaining its evidence status and original subject.

# Integration

~~~text
qualified component owners and current scoped publication authority
   ↓
Tax Result Binding evidence boundary
   ↓
approved catalogue interfaces and evidence review
~~~

# Scalability

No semantic limit is imposed on eligible tax result binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnerEvidenceMissing`, `ScopeDenied`, `DisclosureUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `OwnerRef`, `OfferingId`, `Edition`, `AuthorityRef`, `EventId`, `DocumentRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A product publication event arrives twice and a stale cached permission is revoked. Accept one known Catalogue edition event only; no new stock, bill, source content disclosure or ledger effect. At the tax result binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Carry tax result binding as an explicit typed record of the integration / taxation boundary, retaining its evidence status and original subject. Compare the independent source result, not an inferred write.
