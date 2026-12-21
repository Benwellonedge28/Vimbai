# Ownership

This file owns the authentication binding / methods module surface contract for Integrations `authentication_binding/methods`. The planned target `src/authentication_binding/methods/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1744.

Exact owning design pin: [rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md:1744](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L1744).

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Exchange only explicitly permitted data to approved destinations, under current scope. Do not accept arbitrary commands or treat provider messages as instructions. Expose the mapped local interfaces: `api_key_binding.rs`, `certificate_binding.rs`, `mutual_tls_binding.rs`, `oauth2_binding.rs`, `openid_connect_binding.rs`, `signed_request_binding.rs`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Inert owner-local facade exposes named external interface/profile and opaque supplied method-review references, no authentication flow. Import cannot execute or issue authority. Exact direct Rust child contracts: api_key_binding.rs, oauth2_binding.rs, openid_connect_binding.rs, mutual_tls_binding.rs, certificate_binding.rs, signed_request_binding.rs. Direct owner-local child contracts: `api_key_binding.rs.md`, `certificate_binding.rs.md`, `mutual_tls_binding.rs.md`, `oauth2_binding.rs.md`, `openid_connect_binding.rs.md`, `signed_request_binding.rs.md`.

# Integration

```text
approved provider binding and current Book policy
   ↓
authentication binding / methods module surface
   ↓
safe data admission and redacted telemetry
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible authentication binding / methods module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `DestinationUnapproved`, `DataScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `purpose_scope`, `decision_ref`, `provider_scope`, `policy_edition`, `minimal_fields`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [I05](../../../INTEGRATIONS-ACCEPTANCE-169.md#i05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two toy profiles share method label but distinct version IDs; one supplied review pointer missing. Reader no connection.

Original acceptance trace: `rust/crates/platform/integrations/INTEGRATIONS-ACCEPTANCE-169.md#i05`. This is design qualification only; execution and owner acceptance remain NotRun.
