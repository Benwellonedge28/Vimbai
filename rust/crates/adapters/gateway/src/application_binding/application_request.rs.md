<!-- Application request; planned design only, no implementation claimed. -->

# Ownership

This file owns the application request contract for Gateway `application_binding`. The pinned owner design declares `src/application_binding/application_request.rs` at line 2411.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Application request binding retains the exact original intent, descriptor version and known admission status. Bind only approved owned interfaces; do not arbitrate recognition, review, dispatch to arbitrary locations, or execute caller content. Delivery and domain effects remain distinct. For application request, pin exact intended scope, payload and effective edition. Separate draft, scope check, approval, applied state and ownership evidence.

# Integration

~~~text
approved typed owner request and audience policy
   ↓
Application request
   ↓
scoped recipient and qualified domain service
~~~

# Scalability

No semantic limit is imposed on eligible application request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ProjectionDenied`, `EffectUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_ref`, `operation_id`, `projection_edition`, `audience_ref`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. An extraction payload contains a suggested journal. The adapter hands off review evidence only; no action without owner approval and qualified receipt. Isolated module check: Stage harmless O7 for service S1 while the registry updates later; keep O7 bound to its original addressed version plus pending observation.
