<!-- Catalogue price recommendation binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the price recommendation binding contract for Catalogue `integration/intelligence`. The planned target `src/integration/intelligence/price_recommendation_binding.rs` appears in the pinned master at source line 2068.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Require explicit owner boundaries: Inventory for stock, Procurement for orders, Taxation for qualified rules, Documents for artifacts, Accounting for recognition, Ledger Services for durable posting. Catalogue lifecycle approval cannot confer Book access or execute an external action. Pin price recommendation binding to qualified source basis, exact currency and edition. Retain old receipts/prices and distinguish estimates, accepted values and posting

# Integration

~~~text
qualified component owners and current scoped publication authority
   ↓
Catalogue price recommendation binding contract
   ↓
approved catalogue interfaces and evidence review
~~~

# Scalability

No semantic limit is imposed on eligible price recommendation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `OwnerEvidenceMissing`, `ScopeDenied`, `DisclosureUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `Scope`, `OwnerRef`, `OfferingId`, `Edition`, `AuthorityRef`, `EventId`, `DocumentRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): A product publication event arrives twice and a stale cached permission is revoked. Accept one known Catalogue edition event only; no new stock, bill, source content disclosure or ledger effect. Exercise the archived price recommendation binding invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
