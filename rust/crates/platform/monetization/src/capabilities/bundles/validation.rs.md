<!-- Validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the validation contract for Monetization `capabilities/bundles`. The pinned owner design declares `src/capabilities/bundles/validation.rs` at line 1034.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Plans are profile-scoped data; preserve stable plan and Book IDs without hardcoding a consumer. Personal Basic provides local records, essential statements, backup and export, not budgeting, analysis or managed cloud. For validation, pin the capabilities / bundles record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

# Integration

~~~text
approved Book profile and plan catalogue
   ↓
Validation
   ↓
book-scoped commercial choice and Capabilities
~~~

# Scalability

No semantic limit is imposed on eligible validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `PlanNotOffered`, `CatalogueStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `book_id`, `plan_id`, `catalogue_edition`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. With Household active show only its offers; switching to Personal Basic does not present Household prices or activate budgeting or cloud backup. For the validation boundary, assert the named invariant without changing owner state; record missing coverage separately.
