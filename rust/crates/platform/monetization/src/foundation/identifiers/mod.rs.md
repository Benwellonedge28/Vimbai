<!-- Src Foundation Identifiers composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation identifiers module surface and declared child composition, including `book_type.rs`, `capability.rs`, `invoice.rs`, `plan.rs`, `profile.rs`, `resource.rs`. The pinned owner design declares `src/foundation/identifiers/mod.rs` at line 259.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Plans are profile-scoped data; preserve stable plan and Book IDs without hardcoding a consumer. Personal Basic provides local records, essential statements, backup and export, not budgeting, analysis or managed cloud. Expose the mapped local interfaces: `book_type.rs`, `capability.rs`, `entitlement.rs`, `invoice.rs`, `payment.rs`, `plan.rs`, `profile.rs`, `resource.rs`, `subscription.rs`. Importing has no payment, authority, activation or execution side effects. Keep the previously verified interfaces `book_type.rs`, `capability.rs`, `invoice.rs`, `plan.rs`, `profile.rs`, `resource.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved Book profile and plan catalogue
   ↓
Src Foundation Identifiers composition boundary
   ↓
book-scoped commercial choice and Capabilities
~~~

# Scalability

No semantic limit is imposed on eligible foundation / identifiers module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `PlanNotOffered`, `CatalogueStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `book_id`, `plan_id`, `catalogue_edition`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. With Household active show only its offers; switching to Personal Basic does not present Household prices or activate budgeting or cloud backup. Exercise the composition with the verified neighboring interfaces `book_type.rs`, `capability.rs`, `invoice.rs`, `plan.rs`, `profile.rs`, `resource.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
