# Ownership

This file owns the endpoints / integrations module surface contract for Api Server `endpoints/integrations`. The planned target `src/endpoints/integrations/mod.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 3306.

Exact owning design pin: [rust/apps/api-server/API-SERVER-DESIGN.md:3306](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L3306).

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. Expose only mapped local interfaces: `authorization_binding.rs`, `connection_status.rs`, `connections.rs`, `export_operations.rs`, `external_receipts.rs`, `import_operations.rs`, `provider_catalogue.rs`, `reconciliation.rs`, `routes.rs`, `synchronization.rs`. Imports perform no work and confer no authority.

**File-specific invariant:** Expose exactly routes.rs, provider_catalogue.rs, connections.rs, connection_status.rs, authorization_binding.rs, import_operations.rs, export_operations.rs, synchronization.rs, external_receipts.rs, reconciliation.rs child descriptors; integration connection, registration and invocation outcomes retain independent owner metadata; missing required evidence blocks invocation. Direct owner-local child contracts: `authorization_binding.rs.md`, `connection_status.rs.md`, `connections.rs.md`, `export_operations.rs.md`, `external_receipts.rs.md`, `import_operations.rs.md`, `provider_catalogue.rs.md`, `reconciliation.rs.md`, `routes.rs.md`, `synchronization.rs.md`.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
endpoints / integrations module surface
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible endpoints / integrations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A08](../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect toy integration catalogue with connector descriptor Present and owner authorization Unknown. Preserve all descriptors and nonqualified status, no actual connector operation.

Original acceptance trace: `rust/apps/api-server/API-SERVER-ACCEPTANCE-175.md#a08`. This is design qualification only; execution and owner acceptance remain NotRun.
