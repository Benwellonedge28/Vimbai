<!-- Capability Consistency completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the capability consistency contract for Api Server `composition/validation`. The pinned owner design declares `src/composition/validation/capability_consistency.rs` at line 535.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Registered routes, enabled profile and actual owner readiness are independent. Preserve explicit legacy response shapes and fail typed for unsupported versions. For capability consistency, validate the applicable composition / validation interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

# Integration

~~~text
validated runtime profile and registered route manifest
   ↓
Capability Consistency completeness evidence
   ↓
API startup and health presentation
~~~

# Scalability

No semantic limit is imposed on eligible capability consistency work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedEdition`, `DependencyUnavailable`, `RouteNotDeclared`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `manifest_revision`, `schema_edition`, `profile_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A local profile omits an otherwise registered service: the qualified path returns unsupported without fabricating ready or forwarding elsewhere. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `schema_edition`, `profile_ref`, `readiness_kind` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
