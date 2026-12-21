# Ownership

This file owns the wire binding module surface contract for Gateway `wire_binding`. The planned target `src/wire_binding/mod.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 1463.

Exact planned placement: [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 1463; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Wire parsing and transport response prove only their respective stages. Preserve exact units, edition, explicit absence and typed failed/unknown outcomes; do not infer finance from a success code. Expose only the mapped local interfaces: `content_type_binding.rs`, `contract_version_binding.rs`, `error_envelope_binding.rs`, `message_validation_binding.rs`, `request_envelope_binding.rs`, `response_envelope_binding.rs`, `streaming_message_binding.rs`, `wire_conformance.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Wire binding catalogue keeps contract revision, content type and observed conformance evidence distinct from application execution. Direct child contracts: `content_type_binding.rs`, `contract_version_binding.rs`, `error_envelope_binding.rs`, `message_validation_binding.rs`, `request_envelope_binding.rs`, `response_envelope_binding.rs`, `streaming_message_binding.rs`, `wire_conformance.rs`.

# Integration

```text
typed authorized request and registered response schema
   ↓
wire binding module surface
   ↓
approved consumer and owner handlers
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible wire binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedSchema`, `InvalidInput`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_id`, `request_id`, `content_type`, `outcome_kind`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture declares revision 2 and one content type with conformance NotRun; catalogue lists descriptors and no pass or completed application outcome.

Apply [G03](../../GATEWAY-ACCEPTANCE-174.md#g03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
