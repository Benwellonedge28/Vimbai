<!-- Reporting Binding module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the reporting binding module surface contract for Gateway `reporting_binding`. The pinned owner design declares `src/reporting_binding/mod.rs` at line 2197.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Bind only approved owned interfaces; do not arbitrate recognition, review, dispatch to arbitrary locations, or execute caller content. Delivery and domain effects remain distinct. Expose only the mapped local interfaces: `as_of_request_binding.rs`, `checkpoint_reference_binding.rs`, `report_completeness_binding.rs`, `report_disclosure_binding.rs`, `report_operation_binding.rs`, `report_scope_binding.rs`, `report_stream_binding.rs`, `reporting_gateway_verification.rs`. Importing creates no permission, network action or configuration mutation. Verify these unchanged named child design contracts: `as_of_request_binding.rs`, `checkpoint_reference_binding.rs`, `report_completeness_binding.rs`, `report_disclosure_binding.rs`, `report_operation_binding.rs`, `report_scope_binding.rs`, `report_stream_binding.rs`, `reporting_gateway_verification.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
approved typed owner request and audience policy
   ↓
Reporting Binding module composition
   ↓
scoped recipient and qualified domain service
~~~

# Scalability

No semantic limit is imposed on eligible reporting binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ProjectionDenied`, `EffectUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_ref`, `operation_id`, `projection_edition`, `audience_ref`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An extraction payload contains a suggested journal. The adapter hands off review evidence only; no action without owner approval and qualified receipt. Exercise `as_of_request_binding.rs`, `checkpoint_reference_binding.rs`, `report_completeness_binding.rs`, `report_disclosure_binding.rs`, `report_operation_binding.rs`, `report_scope_binding.rs`, `report_stream_binding.rs`, `reporting_gateway_verification.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
