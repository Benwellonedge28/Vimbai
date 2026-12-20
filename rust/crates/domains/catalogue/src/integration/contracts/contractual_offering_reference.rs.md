<!-- Catalogue contractual offering reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the contractual offering reference contract for Catalogue `integration/contracts`. The planned target `src/integration/contracts/contractual_offering_reference.rs` appears in the pinned master at source line 2009.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Require explicit owner boundaries: Inventory for stock, Procurement for orders, Taxation for qualified rules, Documents for artifacts, Accounting for recognition, Ledger Services for durable posting. Catalogue lifecycle approval cannot confer Book access or execute an external action. Link qualified contractual offering reference to stable source, version, scope and typed status; presence of a reference does not itself establish completed operation

# Integration

~~~text
qualified component owners and current scoped publication authority
   ↓
Catalogue contractual offering reference contract
   ↓
approved catalogue interfaces and evidence review
~~~

# Scalability

No semantic limit is imposed on eligible contractual offering reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `OwnerEvidenceMissing`, `ScopeDenied`, `DisclosureUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `Scope`, `OwnerRef`, `OfferingId`, `Edition`, `AuthorityRef`, `EventId`, `DocumentRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): A product publication event arrives twice and a stale cached permission is revoked. Accept one known Catalogue edition event only; no new stock, bill, source content disclosure or ledger effect. Exercise the archived contractual offering reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
