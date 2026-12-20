<!-- Src Registry module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named registry module interfaces, including `book_binding.rs`, `business_purpose.rs`, `jurisdiction_binding.rs`, `operating_scope.rs`, `organisation_binding.rs`, `partnership_name.rs`, `partnership_profile.rs`, `partnership_reference.rs`, `partnership_registry.rs`. The pinned owner design declares `src/registry/mod.rs` at line 479.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Registration, economic interest and permission to act are independent. Amendments must carry effective dates and approval evidence; overlapping terms are escalated. Expose the mapped local interfaces: `book_binding.rs`, `business_purpose.rs`, `classification/`, `jurisdiction_binding.rs`, `lifecycle/`, `operating_scope.rs`, `organisation_binding.rs`, `partnership_name.rs`, `partnership_profile.rs`, `partnership_reference.rs`, `partnership_registry.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `book_binding.rs`, `business_purpose.rs`, `jurisdiction_binding.rs`, `operating_scope.rs`, `organisation_binding.rs`, `partnership_name.rs`, `partnership_profile.rs`, `partnership_reference.rs`, `partnership_registry.rs`. Importing the group dispatches no work.

# Integration

~~~text
accepted agreement edition and verified party roles
   ↓
Src Registry module boundary
   ↓
partnership registry and authority review
~~~

# Scalability

No semantic limit is imposed on eligible registry module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AgreementEditionConflict`, `RoleUnverified`, `AuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `agreement_id`, `edition`, `effective_interval`, `partner_role`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A partner holds 30 percent economic interest but has no current Book grant. The interest remains reportable by an authorized viewer and the partner receives no access. In a synthetic composition fixture, import each previously qualified child (`book_binding.rs`, `business_purpose.rs`, `jurisdiction_binding.rs`, `operating_scope.rs`, `organisation_binding.rs`, `partnership_name.rs`, `partnership_profile.rs`, `partnership_reference.rs`, `partnership_registry.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
