<!-- Src Contracts composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src contracts module surface and declared child composition, including `availability_provider.rs`, `catalogue_provider.rs`, `classification_provider.rs`, `commands.rs`, `external_reference_provider.rs`, `operation_receipt.rs`, `price_provider.rs`, `queries.rs`, `snapshot_provider.rs`. The pinned owner design declares `src/contracts/mod.rs` at line 353.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Require explicit owner boundaries: Inventory for stock, Procurement for orders, Taxation for qualified rules, Documents for artifacts, Accounting for recognition, Ledger Services for durable posting. Catalogue lifecycle approval cannot confer Book access or execute an external action. Expose these mapped children: `authority_provider.rs`, `availability_provider.rs`, `catalogue_provider.rs`, `classification_provider.rs`, `commands.rs`, `external_reference_provider.rs`, `operation_receipt.rs`, `price_provider.rs`, `queries.rs`, `snapshot_provider.rs`. Module load is inert and cannot alter stock, offer or approval. Keep the previously verified interfaces `availability_provider.rs`, `catalogue_provider.rs`, `classification_provider.rs`, `commands.rs`, `external_reference_provider.rs`, `operation_receipt.rs`, `price_provider.rs`, `queries.rs`, `snapshot_provider.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified component owners and current scoped publication authority
   ↓
Src Contracts composition boundary
   ↓
approved catalogue interfaces and evidence review
~~~

# Scalability

No semantic limit is imposed on eligible contracts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnerEvidenceMissing`, `ScopeDenied`, `DisclosureUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `OwnerRef`, `OfferingId`, `Edition`, `AuthorityRef`, `EventId`, `DocumentRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A product publication event arrives twice and a stale cached permission is revoked. Accept one known Catalogue edition event only; no new stock, bill, source content disclosure or ledger effect. Exercise the composition with the verified neighboring interfaces `availability_provider.rs`, `catalogue_provider.rs`, `classification_provider.rs`, `commands.rs`, `external_reference_provider.rs`, `operation_receipt.rs`, `price_provider.rs`, `queries.rs`, `snapshot_provider.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
