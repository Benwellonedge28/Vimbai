<!-- Src Governance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `approval_binding.rs`, `commercial_authority_reference.rs`, `commercial_policy.rs`, `exception_request.rs`, `governance_evidence.rs`, `policy_revision.rs`, `regulated_offering_reference.rs`. The pinned owner design declares `src/governance/mod.rs` at line 1508.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Require explicit owner boundaries: Inventory for stock, Procurement for orders, Taxation for qualified rules, Documents for artifacts, Accounting for recognition, Ledger Services for durable posting. Catalogue lifecycle approval cannot confer Book access or execute an external action. Expose these mapped children: `approval_binding.rs`, `commercial_authority_reference.rs`, `commercial_policy.rs`, `exception_request.rs`, `governance_evidence.rs`, `policy_revision.rs`, `price_change_requirements.rs`, `publication_requirements.rs`, `regulated_offering_reference.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `approval_binding.rs`, `commercial_authority_reference.rs`, `commercial_policy.rs`, `exception_request.rs`, `governance_evidence.rs`, `policy_revision.rs`, `regulated_offering_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified component owners and current scoped publication authority
   ↓
Src Governance interface composition
   ↓
approved catalogue interfaces and evidence review
~~~

# Scalability

No semantic limit is imposed on eligible governance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnerEvidenceMissing`, `ScopeDenied`, `DisclosureUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `OwnerRef`, `OfferingId`, `Edition`, `AuthorityRef`, `EventId`, `DocumentRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A product publication event arrives twice and a stale cached permission is revoked. Accept one known Catalogue edition event only; no new stock, bill, source content disclosure or ledger effect. For this module, compare closure over `approval_binding.rs`, `commercial_authority_reference.rs`, `commercial_policy.rs`, `exception_request.rs`, `governance_evidence.rs`, `policy_revision.rs`, `regulated_offering_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
