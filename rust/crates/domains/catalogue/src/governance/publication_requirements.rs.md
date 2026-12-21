# Ownership

This file owns the publication requirements contract for Catalogue `governance`. The planned target `src/governance/publication_requirements.rs` appears in the [pinned master](../../CATALOGUE-DESIGN.md) at pinned source line 1511.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants.

# Invariants

Require explicit owner boundaries: Inventory for stock, Procurement for orders, Taxation for qualified rules, Documents for artifacts, Accounting for recognition, Ledger Services for durable posting. Catalogue lifecycle approval cannot confer Book access or execute an external action. Check current authorization, intended audience and fixed snapshot for publication requirements. Denied or incomplete status may not reveal hidden records or sound complete.

Publication requires approval for the selected catalogue and staged revision; labels do not establish scope.

# Integration

```text
qualified component owners and current scoped publication authority
   ↓
publication requirements
   ↓
approved catalogue interfaces and evidence review
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible publication requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnerEvidenceMissing`, `ScopeDenied`, `DisclosureUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `OwnerRef`, `OfferingId`, `Edition`, `AuthorityRef`, `EventId`, `DocumentRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Approve Book A edition 6, then attempt Book B edition 6 publication. Only A's qualified edition becomes visible.

Original acceptance context: Apply [Q](../../CATALOGUE-ACCEPTANCE-160.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
