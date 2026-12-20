<!-- Registry / resource provider; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource provider contract for Monetization `registry/contracts`. The planned target `src/registry/contracts/resource_provider.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 322.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting. No protected effect is executed here.

# Invariants

Plans are profile-scoped data; preserve stable plan and Book IDs without hardcoding a consumer. Personal Basic provides local records, essential statements, backup and export, not budgeting, analysis or managed cloud. For resource provider, pin provider, applicable version and dependency evidence. Report unsupported, unknown and degraded separately; acknowledgement or registration is not readiness. This is a descriptive commercial catalogue or status record; no subscription purchase, charge, entitlement grant or cash movement follows from it.

# Integration

~~~text
approved Book profile and plan catalogue
   ↓
Registry / resource provider
   ↓
book-scoped commercial choice and Capabilities
~~~

# Scalability

No semantic limit is imposed on eligible resource provider work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `PlanNotOffered`, `CatalogueStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `book_id`, `plan_id`, `catalogue_edition`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/registry/contracts/resource_provider.rs, use an isolated fixture for this contract: For resource provider, pin provider, applicable version and dependency evidence. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
