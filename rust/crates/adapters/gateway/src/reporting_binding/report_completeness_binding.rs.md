<!-- Report Completeness Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the report completeness binding contract for Gateway `reporting_binding`. The planned target `src/reporting_binding/report_completeness_binding.rs` is declared in its pinned owner design, line 2203.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Bind only approved owned interfaces; do not arbitrate recognition, review, dispatch to arbitrary locations, or execute caller content. Delivery and domain effects remain distinct. For report completeness binding, resolve an approved registered route, contract version and authorized owner only. Do not expand destination scope or treat a transport response as independently applied.

# Integration

~~~text
approved typed owner request and audience policy
   ↓
Report Completeness Binding
   ↓
scoped recipient and qualified domain service
~~~

# Scalability

No semantic limit is imposed on eligible report completeness binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ProjectionDenied`, `EffectUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_ref`, `operation_id`, `projection_edition`, `audience_ref`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An extraction payload contains a suggested journal. The adapter hands off review evidence only; no action without owner approval and qualified receipt. In the report completeness binding projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
