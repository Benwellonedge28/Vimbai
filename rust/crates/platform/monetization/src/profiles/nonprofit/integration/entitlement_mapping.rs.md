<!-- Profiles/nonprofit / entitlement mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns the entitlement mapping contract for Monetization `profiles/nonprofit/integration`. The planned target `src/profiles/nonprofit/integration/entitlement_mapping.rs` appears in the [pinned master](../../../../MONETIZATION-DESIGN.md) at source line 919.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting. No protected effect is executed here.

# Invariants

Plans are profile-scoped data; preserve stable plan and Book IDs without hardcoding a consumer. Personal Basic provides local records, essential statements, backup and export, not budgeting, analysis or managed cloud. For entitlement mapping, resolve stable Book/profile and plan edition and effective interval, plus observed decision kind. Never transfer commercial entitlement across Books or treat expiry as revocation of authorized local records. This is a descriptive commercial catalogue or status record; no subscription purchase, charge, entitlement grant or cash movement follows from it.

# Integration

~~~text
approved Book profile and plan catalogue
   ↓
Profiles/nonprofit / entitlement mapping
   ↓
book-scoped commercial choice and Capabilities
~~~

# Scalability

No semantic limit is imposed on eligible entitlement mapping work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `PlanNotOffered`, `CatalogueStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `book_id`, `plan_id`, `catalogue_edition`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/profiles/nonprofit/integration/entitlement_mapping.rs, use an isolated fixture for this contract: For entitlement mapping, resolve stable Book/profile and plan edition and effective interval, plus observed decision kind. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
