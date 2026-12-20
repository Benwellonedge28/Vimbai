<!-- Profiles/company / corporate authority; planned design only, no implementation claimed. -->

# Ownership

This file owns the corporate authority contract for Monetization `profiles/company/policies`. The planned target `src/profiles/company/policies/corporate_authority.rs` appears in the [pinned master](../../../../MONETIZATION-DESIGN.md) at source line 827.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting. No protected effect is executed here.

# Invariants

Plans are profile-scoped data; preserve stable plan and Book IDs without hardcoding a consumer. Personal Basic provides local records, essential statements, backup and export, not budgeting, analysis or managed cloud. For corporate authority, authorize the scope, window, unit and configured resource policy; deduplicate observations and surface backpressure without semantic record limits. Descriptive catalogue or compatibility metadata only. No prices, price recommendations, commercial claims, transactions or access decisions are authorized or produced here.

# Integration

~~~text
approved Book profile and plan catalogue
   ↓
Profiles/company / corporate authority
   ↓
book-scoped commercial choice and Capabilities
~~~

# Scalability

No semantic limit is imposed on eligible corporate authority work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `PlanNotOffered`, `CatalogueStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `book_id`, `plan_id`, `catalogue_edition`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/profiles/company/policies/corporate_authority.rs, use an isolated fixture for this contract: For corporate authority, authorize the scope, window, unit and configured resource policy; deduplicate observations and surface backpressure without semantic record limits. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.
