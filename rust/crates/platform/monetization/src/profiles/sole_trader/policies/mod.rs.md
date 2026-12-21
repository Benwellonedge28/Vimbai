# Ownership

This file owns the profiles / sole trader / policies module surface contract for Monetization `profiles/sole_trader/policies`. The planned target `src/profiles/sole_trader/policies/mod.rs` appears in the [pinned master](../../../../MONETIZATION-DESIGN.md) at source line 723.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Plans are profile-scoped data; preserve stable plan and Book IDs without hardcoding a consumer. Personal Basic provides local records, essential statements, backup and export, not budgeting, analysis or managed cloud. Expose the mapped local interfaces: `cancellation.rs`, `downgrade.rs`, `expiration.rs`, `offline.rs`, `subscription.rs`, `trial.rs`, `upgrade.rs`. Importing has no payment, authority, activation or execution side effects.

Lifecycle policy references retain explicit editions per sole trader profile without claiming lifecycle execution.

# Integration

```text
approved Book profile and plan catalogue
   ↓
profiles / sole trader / policies module surface
   ↓
book-scoped commercial choice and Capabilities
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible profiles / sole trader / policies module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `PlanNotOffered`, `CatalogueStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `book_id`, `plan_id`, `catalogue_edition`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic profile references renewal policy R2 and cancellation policy C1; both display their original editions and no action follows.

Apply [M01](../../../../MONETIZATION-ACCEPTANCE-168.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
