# Ownership

This file owns the subscription contract for Monetization `profiles/personal/policies`. The planned target `src/profiles/personal/policies/subscription.rs` appears in the [pinned master](../../../../MONETIZATION-DESIGN.md) at pinned source line 487.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Plans are profile-scoped data; preserve stable plan and Book IDs without hardcoding a consumer. Personal Basic provides local records, essential statements, backup and export, not budgeting, analysis or managed cloud. For subscription, resolve stable Book/profile and plan edition and effective interval, plus observed decision kind. Never transfer commercial entitlement across Books or treat expiry as revocation of authorized local records.

Keep Personal Basic local-recordkeeping scope separate from paid capability catalogue and real subscriptions; listing a plan does not charge or unlock features.

# Integration

```text
approved Book profile and plan catalogue
   ↓
subscription
   ↓
book-scoped commercial choice and Capabilities
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible subscription work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `PlanNotOffered`, `CatalogueStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `book_id`, `plan_id`, `catalogue_edition`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Approved Basic edition shows local recordkeeping only, with no budgeting, financial analysis or managed cloud storage. Showing an explicitly paid offer comparison does not change Basic access or activate that offer.

Shared acceptance context: Apply [M01](../../../../MONETIZATION-ACCEPTANCE-168.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
