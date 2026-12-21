# Ownership

This file owns the foundation module surface contract for Integrations `foundation`. The planned target `src/foundation/mod.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 441.

Exact planned placement: [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 441; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Registration is metadata, not current authorization, readiness or verified outcome. Only approved data exchange with a registered provider and typed closed contracts is in scope. Expose the mapped local interfaces: `authority_reference.rs`, `connection_id.rs`, `connector_id.rs`, `direction.rs`, `exchange_id.rs`, `integration_id.rs`, `lifecycle_state.rs`, `mapping_id.rs`, `operation_id.rs`, `provenance_reference.rs`, `provider_id.rs`, `revision.rs`, `scope.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: The integration foundation facade exposes typed stable identifiers, declared revision and direction metadata, without equating descriptors to real operation outcomes. Direct child contracts: `authority_reference.rs`, `connection_id.rs`, `connector_id.rs`, `direction.rs`, `exchange_id.rs`, `integration_id.rs`, `lifecycle_state.rs`, `mapping_id.rs`, `operation_id.rs`, `provenance_reference.rs`, `provider_id.rs`, `revision.rs`, `scope.rs`.

# Integration

```text
approved provider registry and scoped consumer request
   ↓
foundation module surface
   ↓
integration qualification
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownConnector`, `UnsupportedContract`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `connector_id`, `provider_id`, `contract_edition`, `scope_ref`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read fictional integration I1, connector C1 and operation O1 with outcome unknown; retain distinct identifiers and unknown status.

Apply [I01](../../INTEGRATIONS-ACCEPTANCE-169.md#i01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
