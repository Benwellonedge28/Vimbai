<!-- Api-Server scope requirement; planned design only, no implementation claimed. -->

# Ownership

This file owns the scope requirement contract for Api Server `routing/metadata`. The planned target `src/routing/metadata/scope_requirement.rs` appears in the pinned master at source line 663.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Registered routes, enabled profile and actual owner readiness are independent. Preserve explicit legacy response shapes and fail typed for unsupported versions. For scope requirement, use only current verified scoped evidence. Omit unauthorized content and metadata; a cached decision or response carries no fresh authority.

# Integration

~~~text
validated runtime profile and registered route manifest
   ↓
Api-Server scope requirement
   ↓
API startup and health presentation
~~~

# Scalability

No semantic limit is imposed on eligible scope requirement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedEdition`, `DependencyUnavailable`, `RouteNotDeclared`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `manifest_revision`, `schema_edition`, `profile_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A local profile omits an otherwise registered service: the qualified path returns unsupported without fabricating ready or forwarding elsewhere. Separately verify this scope requirement read model reports unavailable rather than making an unqualified owner result appear complete.
